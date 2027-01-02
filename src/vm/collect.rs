//! The garbage collector: which objects nothing needs any more.
//!
//! It runs only between calls. No register holds an object then, so all that
//! are needed can be reached from those that the host keeps. Only
//! [texts](super::texts) and [arrays](super::arrays) are freed during a call too.

use std::cmp::Reverse;
use std::iter::once;

use super::arrays::Arrays;
use super::objects::{Object, Objects};
use super::session::CallErrorKind;
use crate::bytecode::Bytecode;
use crate::types::References;

/// How many bytes have to be new at least before it is worth to look again.
pub(super) const LEAST_NEW: usize = 64 * 1024;

impl Objects {
    /// Keeps an object until it is released as often.
    pub(super) fn keep(&mut self, object: Object) -> Result<(), CallErrorKind> {
        let number = self.number(object)?;
        if number != 0 {
            *self.kept.entry(number).or_insert(0) += 1;
        }
        Ok(())
    }

    pub(super) fn release(&mut self, object: Object) -> Result<(), CallErrorKind> {
        let number = self.number(object)?;
        if let Some(count) = self.kept.get_mut(&number) {
            *count -= 1;
            if *count == 0 {
                self.kept.remove(&number);
            }
        }
        Ok(())
    }

    /// Whether so much is new that it is worth to look for unused objects.
    /// `others` is what all texts and arrays take, and `memory` what everything may take.
    pub(super) fn is_due(&self, others: usize, memory: usize) -> bool {
        let threshold = self.used + self.used.max(LEAST_NEW);
        // Otherwise a script would run out of memory before.
        let threshold = threshold.min(self.used + memory.saturating_sub(self.used) / 2);
        self.is_unfinished || self.bytes() + others >= threshold
    }

    /// Frees all objects that are destroyed and that nothing can reach, and all arrays
    /// that are left without an owner. Gives
    /// those that nothing can reach either, but which have to be destroyed
    /// first, the oldest last.
    // Seen in UZDoom 5.0.4: the oldest dies first, and all of them can still
    // reach each other until then.
    pub(super) fn sweep(&mut self, arrays: &mut Arrays, bytecode: &Bytecode) -> Vec<u32> {
        self.is_unfinished = false;
        let mut is_reached = vec![false; self.places.len()];
        let kept = self.kept.keys().copied().collect();
        let mut are_used = arrays.none_reached();
        self.reach(kept, &mut is_reached, arrays, &mut are_used, bytecode);
        let is_left = |(number, is_reached): (u32, &bool)| (!is_reached).then_some(number);
        let left: Vec<_> = (0..).zip(&is_reached).filter_map(is_left).collect();
        let mut dying = left.clone();
        dying.retain(|it| self.born(*it) != 0 && !self.is_destroyed(*it));
        dying.sort_unstable_by_key(|it| Reverse(self.born(*it)));
        let unused = left.iter().map(|it| self.bytes_of(*it));
        self.used = self.bytes().saturating_sub(unused.sum()) + arrays.bytes_of(&are_used);
        // What they refer to must not be freed yet.
        let waiting = dying.clone();
        self.reach(waiting, &mut is_reached, arrays, &mut are_used, bytecode);
        arrays.sweep(&are_used);
        for number in left {
            if is_reached.get(number as usize) == Some(&false) {
                self.free(number);
            }
        }
        dying
    }

    /// The numbers of all objects.
    pub(super) fn numbers(&self) -> impl Iterator<Item = u32> {
        let numbers = (0..).take(self.places.len());
        numbers.filter(|it| self.born(*it) != 0)
    }

    /// The values of those fields of some objects that `choose` picks. For each class of
    /// an object there is also a 0, so that the number of values tells how much work
    /// it was.
    pub(super) fn fields(
        &self,
        bytecode: &Bytecode,
        objects: impl Iterator<Item = u32>,
        choose: fn(&References) -> &Vec<u16>,
    ) -> impl Iterator<Item = u64> {
        objects.flat_map(move |number| {
            let class = self.class(number).ok();
            let classes = class.into_iter().flat_map(|it| bytecode.lineage(it));
            let classes = classes.filter_map(|it| bytecode.classes.get(it.index()));
            classes.flat_map(move |it| {
                let fields = choose(&it.references).iter();
                once(0).chain(fields.filter_map(move |it| self.field(number, *it).ok()))
            })
        })
    }

    /// Marks these objects and all that can be reached from them. A field whose
    /// object is destroyed becomes `null`, as it reads as that anyway, and so does an
    /// element of an array.
    ///
    /// They wait in a list and not on the stack of the host, so that a script
    /// can have a long row of them.
    fn reach(
        &mut self,
        mut waiting: Vec<u32>,
        is_reached: &mut [bool],
        arrays: &mut Arrays,
        are_used: &mut [bool],
        bytecode: &Bytecode,
    ) {
        for number in &waiting {
            if let Some(place) = is_reached.get_mut(*number as usize) {
                *place = true;
            }
        }
        while let Some(number) = waiting.pop() {
            let class = self.class(number).ok();
            let classes = class.into_iter().flat_map(|it| bytecode.lineage(it));
            let classes = classes.filter_map(|it| bytecode.classes.get(it.index()));
            let mut use_object = |objects: &Self, value: &mut u64| {
                let target = u32::try_from(*value).unwrap_or(0);
                if objects.is_destroyed(target) {
                    *value = 0;
                } else if let Some(is_reached) = is_reached.get_mut(target as usize)
                    && target != 0
                    && !*is_reached
                {
                    *is_reached = true;
                    waiting.push(target);
                }
            };
            for class in classes {
                for field in &class.references.objects {
                    let mut value = self.field(number, *field).unwrap_or(0);
                    use_object(self, &mut value);
                    let _exists = self.set_field(number, *field, value);
                }
                for field in &class.references.arrays {
                    let array = self.field(number, *field).unwrap_or(0);
                    arrays.reach(array, are_used, |value| use_object(self, value));
                }
            }
        }
    }
}
