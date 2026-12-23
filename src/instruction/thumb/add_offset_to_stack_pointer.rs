use std::fmt;

use crate::{bitwise::bit, cpu::cpu::CPU, opcode::ThumbCode};

pub struct AddOffsetToStackPointer {
    offset: u32,
    is_negative: bool,
}

impl AddOffsetToStackPointer {
    pub fn from_thumbcode(thumbcode: ThumbCode) -> Self {
        Self {
            offset: (thumbcode.0 & 0x7F) as u32,
            is_negative: bit(thumbcode, 7),
        }
    }

    pub fn execute(&self, cpu: &mut CPU) {
        let current_stack_pointer = cpu.registers.get_register_by_index(13);
        let offset_value = self.offset << 2;

        let new_stack_pointer = if self.is_negative {
            current_stack_pointer.wrapping_sub(offset_value)
        } else {
            current_stack_pointer.wrapping_add(offset_value)
        };

        cpu.registers.set_register_by_index(13, new_stack_pointer);

        cpu.registers.increment_program_counter();
    }
}

impl fmt::Debug for AddOffsetToStackPointer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Add Offset To Stack Pointer")
            .field("Offset", &format_args!("0x{:02X}", &self.offset))
            .field("Is Negative", &self.is_negative)
            .finish()
    }
}
