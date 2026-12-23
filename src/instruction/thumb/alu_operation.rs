use std::fmt;

use crate::{
    cpu::cpu::CPU,
    opcode::ThumbCode,
    utils::{
        arithmetic::subtract_set_flags,
        condition::{
            determine_carry_flag_from_addition, determine_carry_flag_from_compare,
            determine_negative_flag, determine_overflow_flag_from_addition,
            determine_overflow_flag_from_compare, determine_zero_flag,
        },
    },
};

#[derive(PartialEq)]
enum Operation {
    And,
    ExclusiveOr,
    LogicalShiftLeft,
    LogicalShiftRight,
    ArithmeticShiftRight,
    AddWithCarry,
    SubtractWithCarry,
    RotateRight,
    Test,
    Negate,
    Compare,
    CompareNegative,
    Or,
    Multiply,
    BitClear,
    MoveNot,
}

impl Operation {
    fn from_thumbcode(thumbcode: ThumbCode) -> Self {
        let data_processing_opcode = (thumbcode >> 6) & 0xF;

        match data_processing_opcode {
            0b0000 => Operation::And,
            0b0001 => Operation::ExclusiveOr,
            0b0010 => Operation::LogicalShiftLeft,
            0b0011 => Operation::LogicalShiftRight,
            0b0100 => Operation::ArithmeticShiftRight,
            0b0101 => Operation::AddWithCarry,
            0b0110 => Operation::SubtractWithCarry,
            0b0111 => Operation::RotateRight,
            0b1000 => Operation::Test,
            0b1001 => Operation::Negate,
            0b1010 => Operation::Compare,
            0b1011 => Operation::CompareNegative,
            0b1100 => Operation::Or,
            0b1101 => Operation::Multiply,
            0b1110 => Operation::BitClear,
            0b1111 => Operation::MoveNot,
            _ => unreachable!(),
        }
    }
}

impl fmt::Debug for Operation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::And => write!(f, "And"),
            Self::ExclusiveOr => write!(f, "Exclusive Or"),
            Self::LogicalShiftLeft => write!(f, "Logical Shift Left"),
            Self::LogicalShiftRight => write!(f, "Logical Shift Right"),
            Self::ArithmeticShiftRight => write!(f, "Arithmetic Shift Right"),
            Self::AddWithCarry => write!(f, "Add With Carry"),
            Self::SubtractWithCarry => write!(f, "Subtract With Carry"),
            Self::RotateRight => write!(f, "Rotate Right"),
            Self::Test => write!(f, "Test"),
            Self::Negate => write!(f, "Negate"),
            Self::Compare => write!(f, "Compare"),
            Self::CompareNegative => write!(f, "Compare Negative"),
            Self::Or => write!(f, "Or"),
            Self::Multiply => write!(f, "Multiply"),
            Self::BitClear => write!(f, "Bit Clear"),
            Self::MoveNot => write!(f, "Move Not"),
        }
    }
}
pub struct ALUOperation {
    operation: Operation,
    source_register: usize,
    destination_register: usize,
}

impl ALUOperation {
    pub fn from_thumbcode(thumbcode: ThumbCode) -> Self {
        Self {
            operation: Operation::from_thumbcode(thumbcode),
            source_register: ((thumbcode >> 3) & 0x7) as usize,
            destination_register: (thumbcode.0 & 0x7) as usize,
        }
    }

    pub fn execute(&self, cpu: &mut CPU) {
        let source_value = cpu.registers.get_register_by_index(self.source_register);
        let destination_value = cpu
            .registers
            .get_register_by_index(self.destination_register);

        let result = match self.operation {
            Operation::And | Operation::Test => destination_value & source_value,
            Operation::ExclusiveOr => destination_value ^ source_value,
            Operation::Negate => subtract_set_flags(0, source_value, cpu),
            Operation::Or => destination_value | source_value,
            Operation::BitClear => destination_value & !source_value,
            Operation::MoveNot => !source_value,
            Operation::Compare => {
                determine_overflow_flag_from_compare(
                    destination_value as i32,
                    source_value as i32,
                    cpu,
                );
                determine_carry_flag_from_compare(destination_value, source_value, cpu).0
            }
            Operation::CompareNegative => {
                determine_overflow_flag_from_addition(
                    destination_value as i32,
                    source_value as i32,
                    cpu,
                );

                determine_carry_flag_from_addition(destination_value, source_value, cpu).0
            }
            // https://bmchtech.github.io/post/multiply/ -- maybe some day for carry flag lol
            Operation::Multiply => destination_value.wrapping_mul(source_value),
            _ => unimplemented!("{:#?}", self),
        };

        determine_zero_flag(result, cpu);
        determine_negative_flag(result, cpu);

        if !matches!(
            self.operation,
            Operation::Test | Operation::Compare | Operation::CompareNegative
        ) {
            cpu.registers
                .set_register_by_index(self.destination_register, result);
        }

        cpu.registers.increment_program_counter();
    }
}

impl fmt::Debug for ALUOperation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ALU Operation")
            .field("Operation", &self.operation)
            .field("Source Register", &self.source_register)
            .field("Destination Register", &self.destination_register)
            .finish()
    }
}
