use std::fmt;

use crate::{bus::Bus, condition::ConditionCode, cpu::cpu::CPU, opcode::ThumbCode};

pub struct ConditionalBranch {
    condition: ConditionCode,
    offset: i8,
}

impl ConditionalBranch {
    pub fn from_thumbcode(thumbcode: ThumbCode) -> Self {
        Self {
            condition: ConditionCode::from_value(thumbcode.0 >> 8),
            offset: (thumbcode.0 & 0xFF) as i8,
        }
    }

    pub fn execute(&self, cpu: &mut CPU) {
        if self.condition.0 == 0b1110 {
            unimplemented!("Interrupt")
        }

        if self.condition.evaluate(cpu) {
            let new_program_counter = cpu
                .registers
                .get_register_by_index(15)
                .wrapping_add_signed((self.offset as i32) << 1);

            cpu.registers.set_program_counter(new_program_counter);
        } else {
            cpu.registers.increment_program_counter();
        }
    }
}

impl fmt::Debug for ConditionalBranch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Conditional Branch")
            .field("Condition", &self.condition)
            .field("Offset", &format_args!("0x{:02X}", &self.offset))
            .finish()
    }
}
