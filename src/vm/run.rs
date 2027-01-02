//! The loop that carries out instructions.

use std::cell::Cell;

use super::arrays::{Arrays, use_array};
use super::names::SessionNames;
use super::natives::{Call, Run};
use super::objects::{Objects, bytes as object_bytes};
use super::out::NativeCall;
use super::place::Place;
use super::program::Program;
use super::row::use_row;
use super::session::{CallError, CallErrorKind};
use super::texts::{Texts, use_text};
use super::vector::use_vector;
use crate::bytecode::{Bytecode, Class, Code, Instruction, MAX_REGISTERS, Register};
use crate::double;
use crate::integer;
use crate::maths::direction;
use crate::types::{ClassId, FunctionId, Type};

/// Why a call ended early.
#[derive(Debug, Eq, PartialEq)]
pub(super) enum Stop {
    /// It ran as many instructions as allowed.
    Instructions,
    /// More calls were nested than allowed.
    Depth,
    /// More functions of the host were nested than allowed.
    HostDepth,
    /// The values of the running calls and the objects took more memory than
    /// allowed.
    Memory,
    /// A number was divided by 0.
    DivisionByZero,
    /// A field of `null` was used.
    NullObject,
    /// An array with that many elements has none with the index.
    Outside { index: i32, size: u32 },
    /// A function returned a struct in one of its own variables.
    OwnStruct,
    /// A function of the host gave this error, or a format did not fit its values.
    // Behind a thin pointer, as a larger result made all calls slower.
    Other(Box<CallError>),
    /// The bytecode is faulty, which the verifier rules out.
    Broken,
}

/// How many running functions a [`Failure`] names.
pub(super) const MAX_TRACED: usize = 100;

/// Why and where a call ended early.
#[derive(Debug)]
pub(super) struct Failure {
    pub(super) stop: Stop,
    /// The functions that were running and the instruction that each had
    /// reached, the innermost first.
    pub(super) running: Vec<(FunctionId, usize)>,
    /// How many more were running.
    pub(super) left_out: usize,
}

/// A program together with the functions of the host that it calls.
pub(super) struct Linked<'a, H> {
    pub(super) program: &'a Program,
    /// One for each function of the program, missing if it is a script's.
    pub(super) natives: &'a [Option<Run<H>>],
}

// Written out, because deriving them would ask the same of `H`.
impl<H> Clone for Linked<'_, H> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<H> Copy for Linked<'_, H> {}

/// The running calls and their registers.
///
/// Calls of scripts among each other live here and not on the stack of the
/// host, so that no script can use that up.
#[derive(Debug, Default)]
pub(super) struct Machine {
    registers: Vec<u64>,
    /// The running functions, the innermost last.
    frames: Vec<Frame>,
    pub(super) shared: Shared,
    pub(super) max_depth: usize,
    /// How many functions of the host are running. Unlike those of scripts,
    /// they use the stack of the host.
    host_depth: usize,
    /// How many times one was called.
    host_calls: u64,
    pub(super) max_host_depth: usize,
}

/// What the instructions of all functions use, besides their registers.
// In one struct, as another reference made all instructions slower.
#[derive(Debug, Default)]
pub struct Shared {
    /// How many instructions may still run.
    pub(super) instructions_left: u64,
    pub(super) objects: Objects,
    pub(super) texts: Texts,
    pub(super) arrays: Arrays,
    pub(super) names: SessionNames,
    /// How many bytes the registers of all running calls take.
    pub(super) register_bytes: usize,
    /// The same for these and the objects, texts, arrays and names.
    pub(super) max_memory: usize,
}

impl Shared {
    /// How many more bytes may be used.
    pub(super) const fn available(&self) -> usize {
        let values = self.objects.bytes() + self.texts.bytes() + self.names.bytes();
        let values = values + self.arrays.bytes();
        self.max_memory.saturating_sub(self.register_bytes + values)
    }

    /// Whether a search for unused texts and arrays could find any, as some are new.
    pub(super) const fn has_new(&self) -> bool {
        self.texts.has_new() || self.arrays.has_new()
    }
}

#[derive(Debug)]
struct Frame {
    function: FunctionId,
    /// The instruction that runs next.
    next: usize,
    /// Where its registers start among all.
    base: usize,
}

/// The registers of one function. There are always as many as a [`Register`]
/// can name, so that each access is sure to succeed without a check.
pub(super) type Window = [u64; MAX_REGISTERS];

/// The error for an element that an array does not have any more.
fn gone(stop: Stop) -> CallError {
    match stop {
        Stop::Outside { index, size } => CallError::outside(index, size),
        _ => CallError::of(CallErrorKind::Internal),
    }
}

impl Machine {
    pub(super) fn new(texts: Texts, arrays: Arrays, names: SessionNames) -> Self {
        let shared = Shared {
            texts,
            arrays,
            names,
            ..Shared::default()
        };
        Self {
            shared,
            ..Self::default()
        }
    }

    /// Forgets the calls that a panic of the host left running.
    pub(super) fn clear(&mut self) {
        self.frames.clear();
        self.host_depth = 0;
    }

    pub(super) const fn objects(&self) -> &Objects {
        &self.shared.objects
    }

    pub(super) const fn objects_mut(&mut self) -> &mut Objects {
        &mut self.shared.objects
    }

    /// Reads what lies at a place.
    pub(super) fn at(&self, place: Place) -> Result<u64, CallError> {
        let value = match place {
            Place::Nowhere => return Err(CallError::of(CallErrorKind::NullObject)),
            Place::Register(index) => self.registers.get(index).copied(),
            Place::Field(object, field) => self.objects().field(object, field).ok(),
            Place::Element(array, index) => {
                return self.shared.arrays.value(array, index).map_err(gone);
            }
        };
        value.ok_or_else(|| CallError::of(CallErrorKind::Internal))
    }

    /// Sets what lies at a place.
    pub(super) fn set_at(&mut self, place: Place, value: u64) -> Result<(), CallError> {
        let found = match place {
            Place::Nowhere => return Err(CallError::of(CallErrorKind::NullObject)),
            Place::Register(index) => {
                let register = self.registers.get_mut(index);
                register.map(|it| *it = value)
            }
            Place::Field(object, field) => self.objects_mut().set_field(object, field, value).ok(),
            Place::Element(array, index) => {
                let arrays = &mut self.shared.arrays;
                return arrays.set_value(array, index, value).map_err(gone);
            }
        };
        found.ok_or_else(|| CallError::of(CallErrorKind::Internal))
    }

    /// The registers from `base` on, and what they refer to.
    // The program of the host is compiled with a copy of its own.
    #[inline]
    pub(super) fn registers_from(&mut self, base: usize) -> (&mut [u64], &mut Shared) {
        let registers = self.registers.get_mut(base..).unwrap_or_default();
        (registers, &mut self.shared)
    }

    /// Checks that objects from the host, in the registers from `base` on, have the
    /// classes that a script expects.
    pub(super) fn expect(
        &self,
        bytecode: &Bytecode,
        types: impl Iterator<Item = Type>,
        base: usize,
    ) -> Result<(), CallErrorKind> {
        let mut place = base;
        for needed in types {
            if let (Type::Object(_), Some(value)) = (needed, self.registers.get(place)) {
                self.expect_object(bytecode, needed, *value)?;
            }
            place += needed.width();
        }
        Ok(())
    }

    /// The same for one value, if it is an object.
    pub(super) fn expect_object(
        &self,
        bytecode: &Bytecode,
        needed: Type,
        value: u64,
    ) -> Result<(), CallErrorKind> {
        let object = int_from_bits(value).cast_unsigned();
        if let Type::Object(needed) = needed
            && object != 0
        {
            let class = self.objects().class(object);
            if !class.is_ok_and(|it| bytecode.is_kind_of(it, needed)) {
                return Err(CallErrorKind::OtherClass);
            }
        }
        Ok(())
    }

    /// Runs a function until it returns, and leaves its results in the registers
    /// from `base` on. If it is virtual, the first argument decides which one runs. Its
    /// arguments stand there too and have to fit. What stands behind them is lost.
    ///
    /// Afterwards only the calls from before are running, even if it failed.
    pub(super) fn call<H>(
        &mut self,
        linked: Linked<'_, H>,
        function: FunctionId,
        base: usize,
        host: &mut H,
    ) -> Result<(), Failure> {
        let before = self.frames.len();
        let bytecode = &linked.program.loaded().bytecode;
        let slot = bytecode.function(function).and_then(|it| it.slot);
        let function = match (slot, self.registers.get(base)) {
            (Some(slot), Some(object)) => self.virtual_function(bytecode, slot, *object),
            _ => Ok(function),
        };
        let entered = function.and_then(|it| self.enter(bytecode, it, base));
        let result = entered.and_then(|()| self.run(linked, before, host));
        result.map_err(|stop| self.abandon(stop, before))
    }

    /// Ends all running calls but the first `before`.
    fn abandon(&mut self, stop: Stop, before: usize) -> Failure {
        let ended = self.frames.get(before..).unwrap_or_default();
        let innermost = ended.iter().rev().take(MAX_TRACED);
        let failure = Failure {
            stop,
            running: innermost
                .map(|frame| (frame.function, frame.next.saturating_sub(1)))
                .collect(),
            left_out: ended.len().saturating_sub(MAX_TRACED),
        };
        self.frames.truncate(before);
        failure
    }

    /// Starts a function whose arguments stand at `base` already.
    fn enter(
        &mut self,
        bytecode: &Bytecode,
        function: FunctionId,
        base: usize,
    ) -> Result<(), Stop> {
        if self.frames.len() >= self.max_depth {
            return Err(Stop::Depth);
        }
        self.add_registers(bytecode, base)?;
        self.frames.push(Frame {
            function,
            next: 0,
            base,
        });
        Ok(())
    }

    /// Makes sure that a function has all its registers from `base` on.
    #[inline]
    fn add_registers(&mut self, bytecode: &Bytecode, base: usize) -> Result<(), Stop> {
        let end = base + MAX_REGISTERS;
        if self.registers.len() < end {
            let bytes = (end - self.registers.len()) * size_of::<u64>();
            self.make_available(bytecode, bytes, end)?;
            self.registers.resize(end, 0);
            self.shared.register_bytes += bytes;
        }
        Ok(())
    }

    /// Makes sure that so many bytes may be used, if need be by freeing texts and arrays that
    /// none of the first `end` registers has.
    #[inline]
    fn make_available(
        &mut self,
        bytecode: &Bytecode,
        bytes: usize,
        end: usize,
    ) -> Result<(), Stop> {
        if bytes > self.shared.available() {
            self.look_for_unused(bytecode, end)?;
            if bytes > self.shared.available() {
                return Err(Stop::Memory);
            }
        }
        Ok(())
    }

    /// Frees the texts and arrays that nothing needs any more, unless none is new. The
    /// running functions have only the first `end` registers.
    #[cold]
    fn look_for_unused(&mut self, bytecode: &Bytecode, end: usize) -> Result<(), Stop> {
        if !self.shared.has_new() {
            return Ok(());
        }
        let count = self.free_unused(bytecode, end);
        self.shared.count_work(count * size_of::<u64>())
    }

    /// Frees all arrays that no object, no array and none of the first `end` registers
    /// has, and then the texts in the same way. Gives how many values it had to look at.
    // A register can have another number that only looks like that of an array. That one
    // stays for now.
    pub(super) fn free_unused(&mut self, bytecode: &Bytecode, end: usize) -> usize {
        let registers = self.registers.iter().take(end).copied();
        let Shared {
            objects,
            texts,
            arrays,
            ..
        } = &mut self.shared;
        let mut count = 0;
        let mut is_reached = arrays.none_reached();
        if !is_reached.is_empty() {
            let fields = objects.fields(bytecode, objects.numbers(), |it| &it.arrays);
            for value in registers.clone().chain(fields) {
                count += 1;
                // What the objects in them have is there anyway.
                arrays.reach(value, &mut is_reached, |_| count += 1);
            }
        }
        // Even without any, so that the search counts as done.
        arrays.sweep(&is_reached);
        let fields = objects.fields(bytecode, objects.numbers(), |it| &it.texts);
        count += texts.sweep(registers.chain(fields).chain(arrays.texts()));
        arrays.set_looked_at(count);
        count
    }

    /// The same for the arguments of the next [`Self::call`], with the memory that
    /// all of their texts need. What stands from `base` on is lost.
    #[inline]
    pub(super) fn make_room(
        &mut self,
        bytecode: &Bytecode,
        base: usize,
        bytes: usize,
    ) -> Result<(), Failure> {
        let before = self.frames.len();
        let added = self.add_registers(bytecode, base);
        let added = added.and_then(|()| match bytes {
            0 => Ok(()),
            _ => self.make_room_for_texts(bytecode, base, bytes),
        });
        added.map_err(|stop| self.abandon(stop, before))
    }

    /// Makes sure that the host can pass texts of so many bytes together, so that none
    /// of them is freed for another.
    fn make_room_for_texts(
        &mut self,
        bytecode: &Bytecode,
        end: usize,
        bytes: usize,
    ) -> Result<(), Stop> {
        if !self.shared.has_room(bytes)? {
            self.look_for_unused(bytecode, end)?;
            if !self.shared.has_room(bytes)? {
                return Err(Stop::Memory);
            }
        }
        self.shared.count_new(bytes)
    }

    /// Runs until only the first `before` calls are left. The results of the
    /// last function to return are left in its first registers.
    fn run<H>(&mut self, linked: Linked<'_, H>, before: usize, host: &mut H) -> Result<(), Stop> {
        let bytecode = &linked.program.loaded().bytecode;
        while self.frames.len() > before {
            let frame = self.frames.last_mut().ok_or(Stop::Broken)?;
            let function = bytecode.function(frame.function).ok_or(Stop::Broken)?;
            let Some(code) = &function.code else {
                // Only the host or a virtual call comes here.
                let (id, base) = (frame.function, frame.base);
                self.frames.pop();
                self.call_native(linked, id, base, host)?;
                continue;
            };
            let registers = self.registers.get_mut(frame.base..);
            let window = registers.and_then(<[u64]>::first_chunk_mut);
            let window = window.ok_or(Stop::Broken)?;
            match run_function(code, &mut frame.next, window, &mut self.shared)? {
                Step::New(class, to) => {
                    let place = frame.base + usize::from(to.0);
                    let class_found = bytecode.classes.get(class.index());
                    let class_found = class_found.ok_or(Stop::Broken)?;
                    let end = frame.base + MAX_REGISTERS;
                    self.make_available(bytecode, object_bytes(class_found.fields), end)?;
                    self.create(class, class_found, place)?;
                }
                Step::FreeUnused => {
                    let end = frame.base + MAX_REGISTERS;
                    self.look_for_unused(bytecode, end)?;
                }
                Step::IsClass(object, class, to) => {
                    let base = frame.base;
                    let (from, to) = (usize::from(object.0), usize::from(to.0));
                    let is_so = self.is_class(bytecode, base + from, class)?;
                    let place = self.registers.get_mut(base + to);
                    *place.ok_or(Stop::Broken)? = is_so.into();
                }
                Step::ClassName(object, to) => {
                    let base = frame.base;
                    let object = self.registers.get(base + usize::from(object.0));
                    let object = int_from_bits(*object.ok_or(Stop::Broken)?).cast_unsigned();
                    let class = self.shared.objects.class(object)?;
                    let name = bytecode.classes.get(class.index()).and_then(|it| it.value);
                    let place = self.registers.get_mut(base + usize::from(to.0));
                    *place.ok_or(Stop::Broken)? = name.ok_or(Stop::Broken)?.0.into();
                }
                Step::Cast(object, class, to) => {
                    let base = frame.base;
                    let (from, to) = (base + usize::from(object.0), base + usize::from(to.0));
                    let is_so = self.is_class(bytecode, from, class)?;
                    let object = self.registers.get(from).copied();
                    let place = self.registers.get_mut(to).ok_or(Stop::Broken)?;
                    *place = object.filter(|_| is_so).unwrap_or(0);
                }
                Step::PlaceOfRegister(from, to) => {
                    let place = Place::Register(frame.base + usize::from(from.0));
                    set(window, to, place.to_bits());
                }
                Step::LoadPlace(index, to, is_object) => {
                    let to = frame.base + usize::from(to.0);
                    let value = *self.registers.get(index).ok_or(Stop::Broken)?;
                    let objects = &self.shared.objects;
                    let value = if is_object {
                        objects.living(value)
                    } else {
                        value
                    };
                    *self.registers.get_mut(to).ok_or(Stop::Broken)? = value;
                }
                Step::StorePlace(index, from) => {
                    let value = get(window, from);
                    *self.registers.get_mut(index).ok_or(Stop::Broken)? = value;
                }
                Step::LoadPlaces(index, to, width) => {
                    let (to, end) = (frame.base + usize::from(to.0), index + usize::from(width));
                    if end.max(to + usize::from(width)) > self.registers.len() {
                        return Err(Stop::Broken);
                    }
                    self.registers.copy_within(index..end, to);
                }
                Step::StorePlaces(index, from, width) => {
                    let from = frame.base + usize::from(from.0);
                    let end = from + usize::from(width);
                    if end.max(index + usize::from(width)) > self.registers.len() {
                        return Err(Stop::Broken);
                    }
                    self.registers.copy_within(from..end, index);
                }
                Step::CheckPlace(index) => {
                    if index >= frame.base {
                        return Err(Stop::OwnStruct);
                    }
                }
                Step::Call(function, first) => {
                    let base = frame.base + usize::from(first.0);
                    self.enter(bytecode, function, base)?;
                }
                Step::CallVirtual(slot, first) => {
                    let base = frame.base + usize::from(first.0);
                    let object = self.registers.get(base).ok_or(Stop::Broken)?;
                    let function = self.virtual_function(bytecode, slot, *object)?;
                    self.enter(bytecode, function, base)?;
                }
                Step::CallNative(function, first) => {
                    let base = frame.base + usize::from(first.0);
                    self.call_native(linked, function, base, host)?;
                }
                Step::Return => {
                    self.frames.pop();
                }
            }
        }
        Ok(())
    }

    /// Whether there is an object at `place` that is one of the class or of one
    /// below it.
    fn is_class(&self, bytecode: &Bytecode, place: usize, class: ClassId) -> Result<bool, Stop> {
        let object = self.registers.get(place).ok_or(Stop::Broken)?;
        let object = int_from_bits(*object).cast_unsigned();
        if object == 0 {
            return Ok(false);
        }
        let found = self.shared.objects.class(object)?;
        Ok(bytecode.is_kind_of(found, class))
    }

    /// The function that an object has at a place of its class.
    fn virtual_function(
        &self,
        bytecode: &Bytecode,
        slot: u16,
        object: u64,
    ) -> Result<FunctionId, Stop> {
        let object = int_from_bits(object).cast_unsigned();
        let class = self.shared.objects.class(object)?;
        let class = bytecode.classes.get(class.index()).ok_or(Stop::Broken)?;
        let function = class.virtuals.get(usize::from(slot));
        function.copied().ok_or(Stop::Broken)
    }

    /// Creates an object and puts its number at `place`.
    fn create(&mut self, id: ClassId, class: &Class, place: usize) -> Result<(), Stop> {
        let object = self.shared.objects.create(id, class.fields)?;
        *self.registers.get_mut(place).ok_or(Stop::Broken)? = int_to_bits(object);
        Ok(())
    }

    /// Calls a function of the host, whose arguments stand at `base` and whose
    /// results are left there.
    fn call_native<H>(
        &mut self,
        linked: Linked<'_, H>,
        function: FunctionId,
        base: usize,
        host: &mut H,
    ) -> Result<(), Stop> {
        let bytecode = &linked.program.loaded().bytecode;
        let declared = bytecode.function(function).ok_or(Stop::Broken)?;
        let native = linked.natives.get(function.index());
        let native = native.and_then(Option::as_ref).ok_or(Stop::Broken)?;
        // Seen in UZDoom 5.0.4: only a function of a script starts without its object.
        if declared.is_method && self.registers.get(base) == Some(&0) {
            return Err(Stop::NullObject);
        }
        if self.host_depth >= self.max_host_depth {
            return Err(Stop::HostDepth);
        }
        let (running, host_depth) = (self.frames.len(), self.host_depth);
        self.host_depth += 1;
        self.host_calls += 1;
        let native_call = NativeCall {
            session: self.objects().session,
            number: self.host_calls,
            function,
        };
        let mut call = Call {
            machine: self,
            linked,
            base,
            host,
            native: Some(native_call),
            copied: Cell::new(0),
        };
        let result = native(&mut call);
        let copied = call.copied.get();
        // More are left if the host caught its own panic.
        self.frames.truncate(running);
        self.host_depth = host_depth;
        let of_host = |error| Stop::Other(Box::new(error));
        result.map_err(of_host)?;
        self.shared.count_work(copied)?;
        let results = declared.signature.results.iter().copied();
        self.expect(bytecode, results, base)
            .map_err(|kind| of_host(CallError::of(kind)))
    }
}

/// What the machine does between the instructions of a function.
pub(super) enum Step {
    New(ClassId, Register),
    /// Frees unused texts and arrays, so that the instruction can run again.
    FreeUnused,
    /// Whether an object is one of the class, with the register for the answer.
    IsClass(Register, ClassId, Register),
    /// The name of the class of an object, with the register for it.
    ClassName(Register, Register),
    /// Like `IsClass`, but the object itself or `null` is the answer.
    Cast(Register, ClassId, Register),
    /// Sets the second register to the place of the first.
    PlaceOfRegister(Register, Register),
    /// Reads a register, counted among all, and tells whether it holds an object.
    LoadPlace(usize, Register, bool),
    /// Sets a register, counted among all.
    StorePlace(usize, Register),
    /// The same for a value of several registers, with the first of each row.
    LoadPlaces(usize, Register, u8),
    StorePlaces(usize, Register, u8),
    /// Asks whether a register, counted among all, belongs to a caller.
    CheckPlace(usize),
    Call(FunctionId, Register),
    CallVirtual(u16, Register),
    CallNative(FunctionId, Register),
    Return,
}

/// Runs one function until it calls another one, returns or creates an object.
// Without the hint, scripts made mostly of calls took half as long again.
#[inline]
fn run_function(
    code: &Code,
    next: &mut usize,
    registers: &mut Window,
    shared: &mut Shared,
) -> Result<Step, Stop> {
    while let Some(instruction) = code.instructions.get(*next) {
        *next += 1;
        let left = shared.instructions_left.checked_sub(1);
        shared.instructions_left = left.ok_or(Stop::Instructions)?;
        match *instruction {
            Instruction::LoadInt { to, value } => set_int(registers, to, value),
            Instruction::Move { to, from } => set(registers, to, get(registers, from)),
            // Too large results wrap around, as in UZDoom 5.0.4.
            Instruction::AddInt { to, left, right } => {
                let sum = int(registers, left).wrapping_add(int(registers, right));
                set_int(registers, to, sum);
            }
            Instruction::AddConstantInt { to, from, value } => {
                set_int(registers, to, int(registers, from).wrapping_add(value));
            }
            Instruction::SubInt { to, left, right } => {
                let difference = int(registers, left).wrapping_sub(int(registers, right));
                set_int(registers, to, difference);
            }
            Instruction::MulInt { to, left, right } => {
                let (left, right) = (int(registers, left), int(registers, right));
                set_int(registers, to, left.wrapping_mul(right));
            }
            Instruction::DivInt { to, left, right } => {
                let result = integer::divide(int(registers, left), int(registers, right));
                set_int(registers, to, result.ok_or(Stop::DivisionByZero)?);
            }
            Instruction::RemInt { to, left, right } => {
                let result = integer::remainder(int(registers, left), int(registers, right));
                set_int(registers, to, result.ok_or(Stop::DivisionByZero)?);
            }
            Instruction::ShlInt { to, left, right } => {
                let (left, right) = (int(registers, left), int(registers, right));
                set_int(registers, to, integer::shift_left(left, right));
            }
            Instruction::ShrInt { to, left, right } => {
                let (left, right) = (int(registers, left), int(registers, right));
                set_int(registers, to, integer::shift_right(left, right));
            }
            Instruction::ShrUnsignedInt { to, left, right } => {
                let (left, right) = (int(registers, left), int(registers, right));
                set_int(registers, to, integer::shift_right_unsigned(left, right));
            }
            Instruction::AndInt { to, left, right } => {
                let (left, right) = (int(registers, left), int(registers, right));
                set_int(registers, to, left & right);
            }
            Instruction::OrInt { to, left, right } => {
                let (left, right) = (int(registers, left), int(registers, right));
                set_int(registers, to, left | right);
            }
            Instruction::XorInt { to, left, right } => {
                let (left, right) = (int(registers, left), int(registers, right));
                set_int(registers, to, left ^ right);
            }
            Instruction::OrderInt { to, left, right } => {
                let (left, right) = (int(registers, left), int(registers, right));
                set_int(registers, to, integer::order(left, right));
            }
            Instruction::NegInt { to, from } => {
                set_int(registers, to, int(registers, from).wrapping_neg());
            }
            Instruction::NotInt { to, from } => {
                set_int(registers, to, !int(registers, from));
            }
            Instruction::EqualInt { to, left, right } => {
                let is_so = int(registers, left) == int(registers, right);
                set(registers, to, is_so.into());
            }
            Instruction::NotEqualInt { to, left, right } => {
                let is_so = int(registers, left) != int(registers, right);
                set(registers, to, is_so.into());
            }
            Instruction::LessInt { to, left, right } => {
                let is_so = int(registers, left) < int(registers, right);
                set(registers, to, is_so.into());
            }
            Instruction::LessEqualInt { to, left, right } => {
                let is_so = int(registers, left) <= int(registers, right);
                set(registers, to, is_so.into());
            }
            Instruction::DivUint { to, left, right } => {
                let (left, right) = (uint(registers, left), uint(registers, right));
                let result = left.checked_div(right).ok_or(Stop::DivisionByZero)?;
                set(registers, to, result.into());
            }
            Instruction::RemUint { to, left, right } => {
                let (left, right) = (uint(registers, left), uint(registers, right));
                let result = left.checked_rem(right).ok_or(Stop::DivisionByZero)?;
                set(registers, to, result.into());
            }
            Instruction::OrderUint { to, left, right } => {
                let (left, right) = (uint(registers, left), uint(registers, right));
                set_int(registers, to, integer::order_unsigned(left, right));
            }
            Instruction::LessUint { to, left, right } => {
                let is_so = uint(registers, left) < uint(registers, right);
                set(registers, to, is_so.into());
            }
            Instruction::LessEqualUint { to, left, right } => {
                let is_so = uint(registers, left) <= uint(registers, right);
                set(registers, to, is_so.into());
            }
            Instruction::IsZero { to, from } => {
                let is_so = int(registers, from) == 0;
                set(registers, to, is_so.into());
            }
            Instruction::IsNotZero { to, from } => {
                let is_so = int(registers, from) != 0;
                set(registers, to, is_so.into());
            }
            Instruction::LoadDouble { to, index } => {
                let value = code.doubles.get(index as usize);
                set_double(registers, to, *value.ok_or(Stop::Broken)?);
            }
            Instruction::LoadText { to, text } => set(registers, to, text.0.into()),
            Instruction::LoadName { to, name } => set(registers, to, name.0.into()),
            Instruction::CompareText { .. }
            | Instruction::JoinText { .. }
            | Instruction::TextToName { .. }
            | Instruction::NameToText { .. }
            | Instruction::Text { .. } => {
                if !use_text(*instruction, registers, shared)? {
                    *next -= 1;
                    return Ok(Step::FreeUnused);
                }
            }
            Instruction::LoadElement { to, array, index } => {
                let (array, index) = (uint(registers, array), uint(registers, index));
                set(registers, to, shared.arrays.value(array, index)?);
            }
            Instruction::OpenArray { .. }
            | Instruction::LoadArray { .. }
            | Instruction::LoadPlaceArray { .. }
            | Instruction::LoadElementObject { .. }
            | Instruction::PlaceOfElement { .. }
            | Instruction::Array { .. } => {
                if let Some(step) = use_array(*instruction, registers, shared)? {
                    if matches!(step, Step::FreeUnused) {
                        *next -= 1;
                    }
                    return Ok(step);
                }
            }
            Instruction::Format { to, from, index } => {
                let values = code.formats.get(index as usize).ok_or(Stop::Broken)?;
                let Some(number) = shared.format(registers, from, values)? else {
                    *next -= 1;
                    return Ok(Step::FreeUnused);
                };
                set(registers, to, number.into());
            }
            Instruction::AddDouble { to, left, right } => {
                let (left, right) = (double(registers, left), double(registers, right));
                set_double(registers, to, left + right);
            }
            Instruction::SubDouble { to, left, right } => {
                let (left, right) = (double(registers, left), double(registers, right));
                set_double(registers, to, left - right);
            }
            Instruction::MulDouble { to, left, right } => {
                let (left, right) = (double(registers, left), double(registers, right));
                set_double(registers, to, left * right);
            }
            Instruction::DivDouble { to, left, right } => {
                let (left, right) = (double(registers, left), double(registers, right));
                let result = double::divide(left, right);
                set_double(registers, to, result.ok_or(Stop::DivisionByZero)?);
            }
            Instruction::RemDouble { to, left, right } => {
                let (left, right) = (double(registers, left), double(registers, right));
                let result = double::remainder(left, right);
                set_double(registers, to, result.ok_or(Stop::DivisionByZero)?);
            }
            Instruction::PowDouble { to, left, right } => {
                let (left, right) = (double(registers, left), double(registers, right));
                set_double(registers, to, double::power(left, right));
            }
            Instruction::EqualDouble { to, left, right } => {
                let (left, right) = (double(registers, left), double(registers, right));
                #[expect(clippy::float_cmp, reason = "this is what `==` means")]
                let is_so = left == right;
                set(registers, to, is_so.into());
            }
            Instruction::LikeDouble { to, left, right } => {
                let (left, right) = (double(registers, left), double(registers, right));
                set(registers, to, (double::is_like(left, right)).into());
            }
            Instruction::LessDouble { to, left, right } => {
                let (left, right) = (double(registers, left), double(registers, right));
                set(registers, to, (left < right).into());
            }
            Instruction::LessEqualDouble { to, left, right } => {
                let (left, right) = (double(registers, left), double(registers, right));
                set(registers, to, (left <= right).into());
            }
            Instruction::OrderDouble { to, left, right } => {
                let (left, right) = (double(registers, left), double(registers, right));
                set_int(registers, to, double::order(left, right));
            }
            Instruction::NegDouble { to, from } => {
                set_double(registers, to, -double(registers, from));
            }
            Instruction::Maths { to, from, function } => {
                set_double(registers, to, function.of(double(registers, from)));
            }
            Instruction::ExtremeInt {
                to,
                left,
                right,
                which,
            } => {
                let value = which.of(int(registers, left), int(registers, right));
                set_int(registers, to, value);
            }
            Instruction::ExtremeUint {
                to,
                left,
                right,
                which,
            } => {
                let value = which.of(uint(registers, left), uint(registers, right));
                set(registers, to, value.into());
            }
            Instruction::ExtremeDouble {
                to,
                left,
                right,
                which,
            } => {
                let value = which.of(double(registers, left), double(registers, right));
                set_double(registers, to, value);
            }
            Instruction::AbsInt { to, from } => {
                set_int(registers, to, int(registers, from).wrapping_abs());
            }
            Instruction::Direction { to, y, x } => {
                let value = direction(double(registers, y), double(registers, x));
                set_double(registers, to, value);
            }
            Instruction::IntToDouble { to, from } => {
                set_double(registers, to, int(registers, from).into());
            }
            Instruction::DoubleToInt { to, from } => {
                set_int(registers, to, double::to_int(double(registers, from)));
            }
            Instruction::UintToDouble { to, from } => {
                set_double(registers, to, uint(registers, from).into());
            }
            Instruction::DoubleToUint { to, from } => {
                let value = double::to_uint(double(registers, from));
                set(registers, to, value.into());
            }
            Instruction::IsNotZeroDouble { to, from } => {
                let is_so = double(registers, from) != 0.0;
                set(registers, to, is_so.into());
            }
            Instruction::DoubleToFloat { to, from } => {
                #[expect(clippy::cast_possible_truncation, reason = "this is what it is for")]
                let value = double(registers, from) as f32;
                set_double(registers, to, value.into());
            }
            Instruction::New { to, class } => return Ok(Step::New(class, to)),
            Instruction::IsClass { to, object, class } => {
                return Ok(Step::IsClass(object, class, to));
            }
            Instruction::ClassName { to, object } => return Ok(Step::ClassName(object, to)),
            Instruction::Cast { to, object, class } => {
                return Ok(Step::Cast(object, class, to));
            }
            Instruction::LoadField { to, object, field } => {
                let value = shared.objects.field(uint(registers, object), field)?;
                set(registers, to, value);
            }
            Instruction::LoadObject { to, object, field } => {
                let value = shared
                    .objects
                    .object_field(uint(registers, object), field)?;
                set(registers, to, value);
            }
            Instruction::StoreField {
                object,
                field,
                from,
            } => {
                let value = get(registers, from);
                shared
                    .objects
                    .set_field(uint(registers, object), field, value)?;
            }
            Instruction::PlaceOfRegister { to, from } => {
                return Ok(Step::PlaceOfRegister(from, to));
            }
            Instruction::PlaceOfField { to, object, field } => {
                let place = match uint(registers, object) {
                    0 => Place::Nowhere,
                    object => Place::Field(object, field),
                };
                set(registers, to, place.to_bits());
            }
            Instruction::MovePlace { .. }
            | Instruction::EqualPlace { .. }
            | Instruction::LoadPlace { .. }
            | Instruction::LoadPlaceObject { .. }
            | Instruction::CheckPlace { .. }
            | Instruction::StorePlace { .. } => {
                if let Some(step) = use_place(*instruction, registers, shared)? {
                    return Ok(step);
                }
            }
            Instruction::MoveRow { .. }
            | Instruction::LoadFields { .. }
            | Instruction::StoreFields { .. }
            | Instruction::LoadPlaces { .. }
            | Instruction::StorePlaces { .. } => {
                if let Some(step) = use_row(*instruction, registers, shared)? {
                    return Ok(step);
                }
            }
            Instruction::AddVector { .. }
            | Instruction::SubVector { .. }
            | Instruction::ScaleVector { .. }
            | Instruction::DivideVector { .. }
            | Instruction::NegVector { .. }
            | Instruction::Dot { .. }
            | Instruction::Cross { .. }
            | Instruction::MulQuat { .. }
            | Instruction::TurnVector { .. }
            | Instruction::Quat { .. }
            | Instruction::EqualVector { .. }
            | Instruction::LikeVector { .. } => use_vector(*instruction, registers)?,
            Instruction::Jump { target } => *next = target as usize,
            Instruction::JumpIfZero { value, target } => {
                if int(registers, value) == 0 {
                    *next = target as usize;
                }
            }
            Instruction::JumpIfNotZero { value, target } => {
                if int(registers, value) != 0 {
                    *next = target as usize;
                }
            }
            Instruction::JumpIfEqualInt {
                left,
                right,
                target,
            } => {
                if int(registers, left) == int(registers, right) {
                    *next = target as usize;
                }
            }
            Instruction::JumpIfNotEqualInt {
                left,
                right,
                target,
            } => {
                if int(registers, left) != int(registers, right) {
                    *next = target as usize;
                }
            }
            Instruction::JumpIfLessInt {
                left,
                right,
                target,
            } => {
                if int(registers, left) < int(registers, right) {
                    *next = target as usize;
                }
            }
            Instruction::JumpIfLessEqualInt {
                left,
                right,
                target,
            } => {
                if int(registers, left) <= int(registers, right) {
                    *next = target as usize;
                }
            }
            Instruction::JumpIfLessUint {
                left,
                right,
                target,
            } => {
                if uint(registers, left) < uint(registers, right) {
                    *next = target as usize;
                }
            }
            Instruction::JumpIfLessEqualUint {
                left,
                right,
                target,
            } => {
                if uint(registers, left) <= uint(registers, right) {
                    *next = target as usize;
                }
            }
            Instruction::Switch { value, index } => {
                let cases = code.switches.get(index as usize);
                let cases = cases.ok_or(Stop::Broken)?;
                *next = cases.target(int(registers, value)) as usize;
            }
            Instruction::Call { function, first } => return Ok(Step::Call(function, first)),
            Instruction::CallVirtual { slot, first, .. } => {
                return Ok(Step::CallVirtual(slot, first));
            }
            Instruction::CallNative { function, first } => {
                return Ok(Step::CallNative(function, first));
            }
            Instruction::Return => return Ok(Step::Return),
            Instruction::ReturnValue { from } => {
                set(registers, Register(0), get(registers, from));
                return Ok(Step::Return);
            }
            Instruction::ReturnValues { first, count } => {
                for to in 0..count {
                    let value = get(registers, Register(first.0.saturating_add(to)));
                    set(registers, Register(to), value);
                }
                return Ok(Step::Return);
            }
        }
    }
    Err(Stop::Broken)
}

pub(super) fn get(registers: &Window, from: Register) -> u64 {
    registers.get(usize::from(from.0)).copied().unwrap_or(0)
}

/// Carries out an instruction that uses a place. Gives a step if it is in a
/// register, which can be one of another function.
// On its own, so that the loop stays small for all other instructions.
#[inline(never)]
fn use_place(
    instruction: Instruction,
    registers: &mut Window,
    shared: &mut Shared,
) -> Result<Option<Step>, Stop> {
    let behind = |registers: &Window, place, field| {
        let place = Place::from_bits(get(registers, place));
        place.field(field).ok_or(Stop::Broken)
    };
    match instruction {
        Instruction::MovePlace { to, place, field } => {
            let place = behind(registers, place, field)?;
            set(registers, to, place.to_bits());
        }
        Instruction::CheckPlace { place } => {
            if let Place::Register(index) = Place::from_bits(get(registers, place)) {
                return Ok(Some(Step::CheckPlace(index)));
            }
        }
        Instruction::EqualPlace { to, left, right } => {
            let is_so = get(registers, left) == get(registers, right);
            set(registers, to, is_so.into());
        }
        Instruction::LoadPlace { to, place, field } => match behind(registers, place, field)? {
            Place::Field(object, field) => {
                set(registers, to, shared.objects.field(object, field)?);
            }
            Place::Element(array, index) => {
                set(registers, to, shared.arrays.value(array, index)?);
            }
            Place::Register(index) => return Ok(Some(Step::LoadPlace(index, to, false))),
            Place::Nowhere => return Err(Stop::NullObject),
        },
        Instruction::LoadPlaceObject { to, place, field } => {
            match behind(registers, place, field)? {
                Place::Field(object, field) => {
                    set(registers, to, shared.objects.object_field(object, field)?);
                }
                Place::Element(array, index) => {
                    let object = shared.arrays.value(array, index)?;
                    set(registers, to, shared.objects.living(object));
                }
                Place::Register(index) => return Ok(Some(Step::LoadPlace(index, to, true))),
                Place::Nowhere => return Err(Stop::NullObject),
            }
        }
        Instruction::StorePlace { place, field, from } => match behind(registers, place, field)? {
            Place::Field(object, field) => {
                let value = get(registers, from);
                shared.objects.set_field(object, field, value)?;
            }
            Place::Element(array, index) => {
                let value = get(registers, from);
                shared.arrays.set_value(array, index, value)?;
            }
            Place::Register(index) => return Ok(Some(Step::StorePlace(index, from))),
            Place::Nowhere => return Err(Stop::NullObject),
        },
        _ => return Err(Stop::Broken),
    }
    Ok(None)
}

pub(super) fn set(registers: &mut Window, to: Register, value: u64) {
    if let Some(register) = registers.get_mut(usize::from(to.0)) {
        *register = value;
    }
}

pub(super) fn int(registers: &Window, from: Register) -> i32 {
    int_from_bits(get(registers, from))
}

pub(super) fn uint(registers: &Window, from: Register) -> u32 {
    int(registers, from).cast_unsigned()
}

fn set_int(registers: &mut Window, to: Register, value: i32) {
    set(registers, to, int_to_bits(value));
}

pub(super) fn double(registers: &Window, from: Register) -> f64 {
    f64::from_bits(get(registers, from))
}

fn set_double(registers: &mut Window, to: Register, value: f64) {
    set(registers, to, value.to_bits());
}

/// An `int` is kept in the lower half of a register.
#[expect(clippy::cast_possible_truncation, reason = "the upper half is unused")]
pub(super) const fn int_from_bits(bits: u64) -> i32 {
    (bits as u32).cast_signed()
}

pub(super) const fn int_to_bits(value: i32) -> u64 {
    value.cast_unsigned() as u64
}

#[cfg(test)]
mod tests;
