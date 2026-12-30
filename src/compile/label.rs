//! Places in the bytecode that jumps lead to, before it is known where they are.

use crate::bytecode::Instruction;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Label(usize);

#[derive(Debug, Default)]
pub(super) struct Labels {
    /// The instruction that each label stands for.
    targets: Vec<u32>,
    /// The instructions that jump, and to which label.
    jumps: Vec<(usize, Label)>,
    /// The instruction that the last label bound stands for.
    last: Option<usize>,
}

impl Labels {
    pub(super) fn create(&mut self) -> Label {
        // Until it is bound it leads nowhere, which the verifier would find.
        self.targets.push(u32::MAX);
        Label(self.targets.len() - 1)
    }

    pub(super) fn bind(&mut self, label: Label, instruction: usize) {
        if let Some(target) = self.targets.get_mut(label.0) {
            *target = u32::try_from(instruction).unwrap_or(u32::MAX);
            self.last = Some(instruction);
        }
    }

    pub(super) fn jump_from(&mut self, instruction: usize, to: Label) {
        self.jumps.push((instruction, to));
    }

    /// Whether a jump may lead to this instruction.
    pub(super) fn leads_to(&self, instruction: usize) -> bool {
        self.last == Some(instruction)
    }

    /// Gives all jumps their targets.
    pub(super) fn fill_in(&self, instructions: &mut [Instruction]) {
        for (index, label) in &self.jumps {
            let place = instructions.get_mut(*index);
            let place = place.and_then(Instruction::jump_target_mut);
            if let Some(place) = place {
                *place = self.target(*label);
            }
        }
    }

    /// The instruction that a label stands for.
    pub(super) fn target(&self, label: Label) -> u32 {
        self.targets.get(label.0).copied().unwrap_or(u32::MAX)
    }
}
