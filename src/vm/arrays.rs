//! The arrays of a session.

use std::ops::Range;
use std::sync::Arc;

use super::collect::LEAST_NEW;
use super::place::{MAX_VALUES, Place};
use super::run::{Shared, Step, Stop, Window, get, int_to_bits, set, uint};
use crate::array::ArrayFunction;
use crate::bytecode::{Instruction, Register};
use crate::types::{ArrayLayout, LayoutId};

/// All arrays that scripts have. Each has a number, which counts up from 1. Where a
/// script declares one, a field or register holds that number, or 0 until the array is
/// used for the first time.
#[derive(Debug, Default)]
pub(super) struct Arrays {
    /// Those of the program.
    layouts: Arc<Vec<ArrayLayout>>,
    places: Vec<Entry>,
    /// The places of arrays that are gone.
    free: Vec<u32>,
    /// How much memory all of them take.
    bytes: usize,
    /// How much they took after the last search for unused ones.
    used: usize,
    /// How many values that search looked at.
    looked_at: usize,
    /// Whether one was made or has grown since then.
    has_new: bool,
}

#[derive(Debug)]
struct Entry {
    layout: LayoutId,
    is_used: bool,
    /// Those of each element in a row.
    values: Vec<u64>,
}

/// What an array takes besides its values, with some room for the administration of
/// the memory.
const ARRAY_BYTES: usize = size_of::<Entry>() + 16;

const fn bytes_for(values: usize) -> usize {
    values
        .saturating_mul(size_of::<u64>())
        .saturating_add(ARRAY_BYTES)
}

impl Arrays {
    pub(super) fn new(layouts: Arc<Vec<ArrayLayout>>) -> Self {
        Self {
            layouts,
            ..Self::default()
        }
    }

    pub(super) const fn bytes(&self) -> usize {
        self.bytes
    }

    pub(super) const fn has_new(&self) -> bool {
        self.has_new
    }

    /// The array with the number that a field or register holds. 0 has none.
    fn entry(&self, number: u64) -> Option<(usize, &Entry)> {
        let place = usize::try_from(number).ok()?.checked_sub(1)?;
        let entry = self.places.get(place).filter(|it| it.is_used)?;
        Some((place, entry))
    }

    fn layout(&self, id: LayoutId) -> Result<&ArrayLayout, Stop> {
        self.layouts.get(id.index()).ok_or(Stop::Broken)
    }

    /// Creates an array whose elements are all 0. There has to be memory for it.
    fn create(&mut self, layout: LayoutId) -> Result<u32, Stop> {
        let entry = Entry {
            layout,
            is_used: true,
            values: vec![0; self.layout(layout)?.values()],
        };
        self.bytes += bytes_for(entry.values.capacity());
        self.has_new = true;
        if let Some(number) = self.free.pop() {
            let place = self.places.get_mut((number as usize).saturating_sub(1));
            *place.ok_or(Stop::Broken)? = entry;
            return Ok(number);
        }
        self.places.push(entry);
        u32::try_from(self.places.len()).map_err(|_| Stop::Memory)
    }

    /// Whether it is time to look for unused arrays before another one is made or
    /// grows by so many bytes. Right after a search it never is.
    fn is_due(&self, bytes: usize) -> bool {
        #[cfg(test)]
        if self.has_new && super::texts::ALWAYS_DUE.get() {
            return true;
        }
        // So that searching takes no more time than making them.
        let worth = (self.looked_at * size_of::<u64>()).max(LEAST_NEW);
        let most = self.used.saturating_add(self.used.max(worth));
        self.has_new && self.bytes.saturating_add(bytes) > most
    }

    /// Marks for a search that no array is known to be needed yet.
    pub(super) fn none_reached(&self) -> Vec<bool> {
        vec![false; self.places.len()]
    }

    /// Marks the array with this number and those that are its elements, if it is one.
    /// Calls `use_object` for each value in them that holds an object.
    pub(super) fn reach(
        &mut self,
        number: u64,
        is_reached: &mut [bool],
        mut use_object: impl FnMut(&mut u64),
    ) {
        // They wait in a list, as an array can have very many.
        let mut waiting = vec![number];
        while let Some(number) = waiting.pop() {
            let Some((place, _)) = self.entry(number) else {
                continue;
            };
            let mark = is_reached.get_mut(place);
            let is_new = mark.is_some_and(|it| !std::mem::replace(it, true));
            let Some(entry) = self.places.get_mut(place).filter(|_| is_new) else {
                continue;
            };
            let Some(layout) = self.layouts.get(entry.layout.index()) else {
                continue;
            };
            let references = &layout.references;
            if references.arrays.is_empty() && references.objects.is_empty() {
                continue;
            }
            for element in entry.values.chunks_mut(layout.width.max(1)) {
                for index in &references.arrays {
                    waiting.extend(element.get(usize::from(*index)).filter(|it| **it != 0));
                }
                for index in &references.objects {
                    element
                        .get_mut(usize::from(*index))
                        .map(&mut use_object)
                        .unwrap_or_default();
                }
            }
        }
    }

    /// How much memory the marked arrays take.
    pub(super) fn bytes_of(&self, is_reached: &[bool]) -> usize {
        let marked = self.places.iter().zip(is_reached).filter(|it| *it.1);
        marked.map(|it| bytes_for(it.0.values.capacity())).sum()
    }

    /// Frees all arrays but the marked ones.
    pub(super) fn sweep(&mut self, is_reached: &[bool]) {
        for ((number, entry), is_reached) in (1..).zip(&mut self.places).zip(is_reached) {
            if entry.is_used && !is_reached {
                self.bytes -= bytes_for(entry.values.capacity());
                entry.values = Vec::new();
                entry.is_used = false;
                self.free.push(number);
            }
        }
        self.used = self.bytes;
        self.has_new = false;
    }

    /// Notes how many values a search looked at, which did not only go through arrays.
    pub(super) const fn set_looked_at(&mut self, count: usize) {
        self.looked_at = count;
    }

    /// The values of all elements that hold texts. For each array there is also a 0, so
    /// that the number of values tells how much work it was.
    pub(super) fn texts(&self) -> impl Iterator<Item = u64> {
        let found = self.places.iter().filter(|it| it.is_used);
        found.flat_map(|entry| {
            let layout = self.layouts.get(entry.layout.index());
            let layout = layout.filter(|it| !it.references.texts.is_empty());
            let values = layout.into_iter().flat_map(|layout| {
                let elements = entry.values.chunks(layout.width.max(1));
                elements.flat_map(|element| {
                    let texts = layout.references.texts.iter();
                    texts.filter_map(|it| element.get(usize::from(*it)).copied())
                })
            });
            std::iter::once(0).chain(values)
        })
    }
}

impl Arrays {
    fn values(&self, array: u32) -> &[u64] {
        // There is none for 0, and a free place has no values.
        let entry = self.places.get((array as usize).wrapping_sub(1));
        entry.map_or(&[], |it| &it.values)
    }

    fn values_mut(&mut self, array: u32) -> &mut [u64] {
        let entry = self.places.get_mut((array as usize).wrapping_sub(1));
        entry.map_or(&mut [], |it| &mut it.values)
    }

    /// One of the values of an array, which is an element if each is one value.
    pub(super) fn value(&self, array: u32, index: u32) -> Result<u64, Stop> {
        let value = self.values(array).get(index as usize).copied();
        value.ok_or_else(|| self.outside(array, index))
    }

    pub(super) fn set_value(&mut self, array: u32, index: u32, value: u64) -> Result<(), Stop> {
        match self.values_mut(array).get_mut(index as usize) {
            Some(place) => *place = value,
            None => return Err(self.outside(array, index)),
        }
        Ok(())
    }

    /// Several values in a row.
    pub(super) fn row(&self, array: u32, first: u32, width: u8) -> Result<&[u64], Stop> {
        let row = self.values(array).get(places(first, width));
        row.ok_or_else(|| self.outside(array, first))
    }

    pub(super) fn row_mut(
        &mut self,
        array: u32,
        first: u32,
        width: u8,
    ) -> Result<&mut [u64], Stop> {
        self.row(array, first, width)?;
        let row = self.values_mut(array).get_mut(places(first, width));
        row.ok_or(Stop::Broken)
    }

    /// The error for a value that an array does not have, which can be one of several that
    /// an element has.
    #[cold]
    fn outside(&self, array: u32, value: u32) -> Stop {
        let width = u32::try_from(self.width(array)).unwrap_or(u32::MAX);
        Stop::Outside {
            index: (value / width).cast_signed(),
            size: self.size(array),
        }
    }

    /// How many values each element of an array has.
    fn width(&self, array: u32) -> usize {
        let entry = self.places.get((array as usize).wrapping_sub(1));
        let layout = entry.and_then(|it| self.layouts.get(it.layout.index()));
        layout.map_or(1, |it| it.width.max(1))
    }

    /// How many elements it has.
    fn size(&self, array: u32) -> u32 {
        let count = self.values(array).len() / self.width(array);
        u32::try_from(count).unwrap_or(u32::MAX)
    }

    /// Where an element starts.
    fn place(&self, array: u32, index: u32) -> Result<Place, Stop> {
        let size = self.size(array);
        if index >= size {
            let index = index.cast_signed();
            return Err(Stop::Outside { index, size });
        }
        let first = index as usize * self.width(array);
        let first = u32::try_from(first).map_err(|_| Stop::Broken)?;
        Ok(Place::Element(array, first))
    }
}

fn places(first: u32, width: u8) -> Range<usize> {
    let first = first as usize;
    first..first + usize::from(width)
}

/// How many values an array gets room for at least.
const LEAST_ROOM: usize = 4;

impl Shared {
    /// Makes room in an array for that many more values. Gives `false` if unused arrays have
    /// to be freed first.
    fn make_room(&mut self, array: u32, more: usize) -> Result<bool, Stop> {
        let place = (array as usize).wrapping_sub(1);
        let values = &self.arrays.places.get(place).ok_or(Stop::Broken)?.values;
        let (count, capacity) = (values.len(), values.capacity());
        let needed = count.saturating_add(more);
        if needed <= capacity {
            return Ok(true);
        }
        if needed > MAX_VALUES {
            return Err(Stop::Memory);
        }
        // More than needed, so that the values do not move each time.
        let mut wanted = needed.max(capacity + capacity / 2).max(LEAST_ROOM);
        let bytes = |values: usize| (values - capacity) * size_of::<u64>();
        if bytes(wanted) > self.available() && !self.has_new() {
            // Half of what is left, so that they do not move each time even then.
            wanted = needed.max(capacity + self.available() / size_of::<u64>() / 2);
        }
        if !self.has_room_for_array(bytes(wanted))? {
            return Ok(false);
        }
        self.count_work(count * size_of::<u64>())?;
        let arrays = &mut self.arrays;
        let values = &mut arrays.places.get_mut(place).ok_or(Stop::Broken)?.values;
        values.reserve_exact(wanted - count);
        arrays.bytes += bytes(values.capacity());
        arrays.has_new = true;
        Ok(true)
    }

    /// Calls a function of an array, whose arguments stand from a register on, and gives
    /// its result, or 0 if it has none. Without any, unused arrays have to be freed first.
    fn call_array(
        &mut self,
        function: ArrayFunction,
        registers: &Window,
        array: u32,
        from: Register,
    ) -> Result<Option<u32>, Stop> {
        let size = self.arrays.size(array);
        if function == ArrayFunction::Push && !self.make_room(array, 1)? {
            return Ok(None);
        }
        let entry = self.arrays.places.get_mut((array as usize).wrapping_sub(1));
        let values = &mut entry.ok_or(Stop::Broken)?.values;
        match function {
            ArrayFunction::Size => return Ok(Some(size)),
            ArrayFunction::Push => {
                values.push(get(registers, from));
                return Ok(Some(size));
            }
            ArrayFunction::Clear => values.clear(),
        }
        Ok(Some(0))
    }

    /// Whether an array can be made or grow by so many bytes. If not, unused ones have
    /// to be freed first.
    fn has_room_for_array(&self, bytes: usize) -> Result<bool, Stop> {
        let available = self.available();
        if self.arrays.is_due(bytes) || (bytes > available && self.has_new()) {
            return Ok(false);
        }
        if bytes > available {
            return Err(Stop::Memory);
        }
        Ok(true)
    }

    /// The array whose number this is, or a new one for 0. Without one, unused arrays have
    /// to be freed first.
    fn opened(&mut self, number: u64, layout: LayoutId) -> Result<Option<u64>, Stop> {
        if number != 0 {
            return Ok(Some(number));
        }
        let values = self.arrays.layout(layout)?.values();
        if !self.has_room_for_array(bytes_for(values))? {
            return Ok(None);
        }
        self.count_new(values.saturating_mul(size_of::<u64>()))?;
        Ok(Some(self.arrays.create(layout)?.into()))
    }
}

/// Carries out an instruction that works with arrays. Gives a step if it uses a register
/// that can be one of another function, or if it did nothing, as unused arrays have to be
/// freed first.
// On its own, so that the loop stays small for all other instructions.
#[inline(never)]
pub(super) fn use_array(
    instruction: Instruction,
    registers: &mut Window,
    shared: &mut Shared,
) -> Result<Option<Step>, Stop> {
    match instruction {
        Instruction::OpenArray { to, layout } => {
            let Some(number) = shared.opened(get(registers, to), layout)? else {
                return Ok(Some(Step::FreeUnused));
            };
            set(registers, to, number);
        }
        Instruction::LoadArray {
            to,
            object,
            field,
            layout,
        } => {
            let object = uint(registers, object);
            let before = shared.objects.field(object, field)?;
            let Some(number) = shared.opened(before, layout)? else {
                return Ok(Some(Step::FreeUnused));
            };
            if before == 0 {
                shared.objects.set_field(object, field, number)?;
            }
            set(registers, to, number);
        }
        Instruction::LoadPlaceArray {
            to,
            place,
            field,
            layout,
        } => {
            let place = Place::from_bits(get(registers, place));
            let place = place.field(field).ok_or(Stop::Broken)?;
            let before = match place {
                Place::Nowhere => return Err(Stop::NullObject),
                // Those of a function are made when it starts.
                Place::Register(index) => return Ok(Some(Step::LoadPlace(index, to, false))),
                Place::Field(object, field) => shared.objects.field(object, field)?,
                Place::Element(array, index) => shared.arrays.value(array, index)?,
            };
            let Some(number) = shared.opened(before, layout)? else {
                return Ok(Some(Step::FreeUnused));
            };
            match place {
                Place::Field(object, field) if before == 0 => {
                    shared.objects.set_field(object, field, number)?;
                }
                Place::Element(array, index) if before == 0 => {
                    shared.arrays.set_value(array, index, number)?;
                }
                _ => {}
            }
            set(registers, to, number);
        }
        Instruction::LoadElementObject { to, array, index } => {
            let (array, index) = (uint(registers, array), uint(registers, index));
            let object = shared.arrays.value(array, index)?;
            set(registers, to, shared.objects.living(object));
        }
        Instruction::PlaceOfElement { to, array, index } => {
            let (array, index) = (uint(registers, array), uint(registers, index));
            set(registers, to, shared.arrays.place(array, index)?.to_bits());
        }
        Instruction::Array {
            to,
            array,
            from,
            function,
        } => {
            let array = uint(registers, array);
            let Some(result) = shared.call_array(function, registers, array, from)? else {
                return Ok(Some(Step::FreeUnused));
            };
            if function.has_result() {
                set(registers, to, int_to_bits(result.cast_signed()));
            }
        }
        _ => return Err(Stop::Broken),
    }
    Ok(None)
}

#[cfg(test)]
mod tests;
