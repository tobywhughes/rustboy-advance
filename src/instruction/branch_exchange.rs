use std::fmt;

use crate::{bitwise::bit, cpu::cpu::CPU, opcode::Opcode};

pub struct BranchAndExchange {
    source_register: usize,
}

impl BranchAndExchange {
    pub fn from_opcode(opcode: Opcode) -> Self {
        Self {
            source_register: opcode.0 as usize & 0xF,
        }
    }

    pub fn execute(&self, cpu: &mut CPU) {
        let value = cpu.registers.get_register_by_index(self.source_register);

        if bit(value, 0) {
            cpu.registers
                .current_program_status_register
                .set_thumb_mode();
        } else {
            cpu.registers
                .current_program_status_register
                .clear_thumb_mode();
        }

        cpu.registers.set_program_counter(value);
    }
}

impl fmt::Debug for BranchAndExchange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Branch And Exchange")
            .field("Source Register", &self.source_register)
            .finish()
    }
}
