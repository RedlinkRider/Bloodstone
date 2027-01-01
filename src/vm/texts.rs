//! The texts of a session.

use std::sync::Arc;

use super::run::{Shared, Stop, Window, set, uint};
use crate::bytecode::Instruction;

/// All texts that scripts can have. Each has a number, and 0 is the empty one.
#[derive(Debug, Default)]
pub(super) struct Texts {
    /// Those of the program.
    constants: Arc<Vec<Arc<[u8]>>>,
}

impl Texts {
    pub(super) const fn new(constants: Arc<Vec<Arc<[u8]>>>) -> Self {
        Self { constants }
    }

    pub(super) fn get(&self, number: u32) -> &[u8] {
        let text = self.constants.get(number as usize);
        text.map(|it| &**it).unwrap_or_default()
    }
}

/// How many bytes are as much work as one instruction.
const BYTES_PER_INSTRUCTION: usize = 32;

impl Shared {
    /// Counts the work with that many bytes as instructions, so that a script
    /// cannot run for ever with a few that take long.
    fn count_work(&mut self, bytes: usize) -> Result<(), Stop> {
        let work = u64::try_from(bytes / BYTES_PER_INSTRUCTION).unwrap_or(u64::MAX);
        let left = self.instructions_left.checked_sub(work);
        self.instructions_left = left.ok_or(Stop::Instructions)?;
        Ok(())
    }
}

/// Carries out an instruction that works with text.
// On its own, so that the loop stays small for all other instructions.
#[inline(never)]
pub(super) fn use_text(
    instruction: Instruction,
    registers: &mut Window,
    shared: &mut Shared,
) -> Result<(), Stop> {
    match instruction {
        Instruction::CompareText {
            to,
            left,
            right,
            relation,
        } => {
            let (left, right) = (uint(registers, left), uint(registers, right));
            let least = [left, right].map(|it| shared.texts.get(it).len());
            shared.count_work(least.into_iter().min().unwrap_or(0))?;
            let is_so = relation.holds(shared.texts.get(left), shared.texts.get(right));
            set(registers, to, is_so.into());
        }
        _ => return Err(Stop::Broken),
    }
    Ok(())
}
