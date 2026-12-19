use std::fmt;

use crate::{
    cpu::cpu::CPU,
    opcode::ThumbCode,
    utils::condition::{
        determine_carry_flag_from_addition, determine_carry_flag_from_compare,
        determine_negative_flag, determine_overflow_flag_from_addition,
        determine_overflow_flag_from_compare, determine_zero_flag,
    },
};

#[derive(PartialEq)]
enum Operation {
    Move,
    Compare,
    Add,
    Subtract,
}

impl Operation {
    fn from_thumbcode(thumbcode: ThumbCode) -> Self {
        let data_processing_opcode = (thumbcode >> 11) & 0x3;

        match data_processing_opcode {
            0b00 => Operation::Move,
            0b01 => Operation::Compare,
            0b10 => Operation::Add,
            0b11 => Operation::Subtract,
            _ => unreachable!(),
        }
    }
}

impl fmt::Debug for Operation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Move => write!(f, "Move"),
            Self::Compare => write!(f, "Compare"),
            Self::Add => write!(f, "Add"),
            Self::Subtract => write!(f, "Subtract"),
        }
    }
}

pub struct ImmediateOperation {
    operation: Operation,
    operand_register: usize,
    immediate_value: u32,
}

impl ImmediateOperation {
    pub fn from_thumbcode(thumbcode: ThumbCode) -> Self {
        Self {
            operation: Operation::from_thumbcode(thumbcode),
            operand_register: ((thumbcode.0 >> 8) & 0x7) as usize,
            immediate_value: (thumbcode.0 & 0xFF) as u32,
        }
    }

    pub fn execute(&self, cpu: &mut CPU) {
        match self.operation {
            Operation::Move => {
                cpu.registers
                    .set_register_by_index(self.operand_register, self.immediate_value);

                determine_zero_flag(self.immediate_value, cpu);
                determine_negative_flag(self.immediate_value, cpu);
            }
            Operation::Compare | Operation::Subtract => {
                let source_value = cpu.registers.get_register_by_index(self.operand_register);

                let (result, _) =
                    determine_carry_flag_from_compare(source_value, self.immediate_value, cpu);

                determine_zero_flag(result, cpu);
                determine_negative_flag(result, cpu);
                determine_overflow_flag_from_compare(
                    source_value as i32,
                    self.immediate_value as i32,
                    cpu,
                );

                if self.operation == Operation::Subtract {
                    cpu.registers
                        .set_register_by_index(self.operand_register, result);
                }
            }
            Operation::Add => {
                let source_value = cpu.registers.get_register_by_index(self.operand_register);

                let (result, _) =
                    determine_carry_flag_from_addition(source_value, self.immediate_value, cpu);

                determine_zero_flag(result, cpu);
                determine_negative_flag(result, cpu);
                determine_overflow_flag_from_addition(
                    source_value as i32,
                    self.immediate_value as i32,
                    cpu,
                );

                cpu.registers
                    .set_register_by_index(self.operand_register, result);
            }
        }

        cpu.registers.increment_program_counter();
    }
}

impl fmt::Debug for ImmediateOperation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Immediate Operation")
            .field("Operation", &self.operation)
            .field("Operand Register", &self.operand_register)
            .field(
                "Immediate Value",
                &format_args!("0x{:02X}", &self.immediate_value),
            )
            .finish()
    }
}
