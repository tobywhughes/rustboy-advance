use std::fmt;

use crate::{
    bitwise::bit,
    cpu::cpu::CPU,
    opcode::ThumbCode,
    utils::{
        arithmetic::{add_set_flags, subtract_set_flags},
        condition::{
            determine_carry_flag_from_compare, determine_negative_flag,
            determine_overflow_flag_from_compare, determine_zero_flag,
        },
    },
};

pub struct AdditionSubtraction {
    is_immediate: bool,
    is_subtraction: bool,
    operand_register: usize,
    source_register: usize,
    destination_register: usize,
    immediate_value: u32,
}

impl AdditionSubtraction {
    pub fn from_thumbcode(thumbcode: ThumbCode) -> Self {
        Self {
            is_immediate: bit(thumbcode, 10),
            is_subtraction: bit(thumbcode, 9),
            operand_register: ((thumbcode >> 6) & 0x7) as usize,
            immediate_value: ((thumbcode >> 6) & 0x7) as u32,
            source_register: ((thumbcode >> 3) & 0x7) as usize,
            destination_register: (thumbcode.0 & 0x7) as usize,
        }
    }

    pub fn execute(&self, cpu: &mut CPU) {
        let source_value = cpu.registers.get_register_by_index(self.source_register);

        let operand_value = if self.is_immediate {
            self.immediate_value
        } else {
            cpu.registers.get_register_by_index(self.operand_register)
        };

        let result = if self.is_subtraction {
            subtract_set_flags(source_value, operand_value, cpu)
        } else {
            add_set_flags(source_value, operand_value, cpu)
        };

        cpu.registers
            .set_register_by_index(self.destination_register, result);

        cpu.registers.increment_program_counter();
    }
}

impl fmt::Debug for AdditionSubtraction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let operation_type = if self.is_subtraction {
            "Subtraction"
        } else {
            "Addition"
        };

        let mut debug_struct = f.debug_struct(&operation_type);

        let mut debug_struct_fields = debug_struct
            .field("Destination Register", &self.destination_register)
            .field("Source Register", &self.source_register);

        debug_struct_fields = if self.is_immediate {
            debug_struct_fields.field(
                "Immediate Value",
                &format_args!("0x{:02X}", &self.immediate_value),
            )
        } else {
            debug_struct_fields.field("Operand Register", &self.operand_register)
        };

        debug_struct_fields.finish()
    }
}
