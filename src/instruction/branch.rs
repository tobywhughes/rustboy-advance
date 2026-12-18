use std::fmt;

use crate::{address::Offset, condition::ConditionCode, cpu::cpu::CPU, opcode::Opcode};

// May need to change in the future depending on how I work out the pipeline functionality
const PIPELINE_INCREMENT: i32 = 0x8;

pub struct Branch {
    condition: ConditionCode,
    link: bool,
    offset: Offset,
}

impl Branch {
    pub fn from_opcode(opcode: Opcode) -> Self {
        Self {
            condition: ConditionCode::from_opcode(opcode),
            link: (opcode.0 & 0x01000000) > 0,
            offset: Offset::from_opcode(opcode),
        }
    }

    pub fn execute(&self, cpu: &mut CPU) {
        if !self.condition.evaluate(cpu) {
            cpu.registers.increment_program_counter();
            return;
        }

        let new_program_coutner = cpu
            .registers
            .program_counter()
            .wrapping_add_signed(self.offset.as_i32())
            .wrapping_add_signed(PIPELINE_INCREMENT);

        cpu.registers.set_program_counter(new_program_coutner);
    }
}

impl fmt::Debug for Branch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Branch")
            .field("Condition", &self.condition)
            .field("Link", &self.link)
            .field("Offset", &self.offset)
            .finish()
    }
}
