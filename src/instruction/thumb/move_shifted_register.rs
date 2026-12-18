use std::fmt;

use crate::{
    bus::Bus,
    cpu::cpu::CPU,
    opcode::ThumbCode,
    utils::shift::{arithmetic_shift_right, logical_shift_left, logical_shift_right},
};

enum ShiftOperation {
    LogicalShiftLeft = 0b00,
    LogicalShiftRight = 0b01,
    ArithmeticShiftRight = 0b10,
}

impl ShiftOperation {
    pub fn from_thumbcode(thumbcode: ThumbCode) -> Self {
        let shift_operation_value = (thumbcode.0 >> 11) & 0b11;

        match shift_operation_value {
            0b00 => Self::LogicalShiftLeft,
            0b01 => Self::LogicalShiftRight,
            0b10 => Self::ArithmeticShiftRight,
            _ => panic!("Undefined"),
        }
    }
}

impl fmt::Debug for ShiftOperation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LogicalShiftLeft => write!(f, "LSL"),
            Self::LogicalShiftRight => write!(f, "LSR"),
            Self::ArithmeticShiftRight => write!(f, "ASR"),
        }
    }
}

pub struct MoveShiftedRegister {
    shift_operation: ShiftOperation,
    immediate_value: u32,
    source_register: usize,
    destination_register: usize,
}

impl MoveShiftedRegister {
    pub fn from_thumbcode(thumbcode: ThumbCode) -> Self {
        // destination_register: ((thumbcode.0 >> 8) & 0x7) as usize,

        Self {
            shift_operation: ShiftOperation::from_thumbcode(thumbcode),
            immediate_value: ((thumbcode.0 >> 6) & 0x1F) as u32,
            source_register: ((thumbcode.0 >> 3) & 0x7) as usize,
            destination_register: (thumbcode.0 & 0x7) as usize,
        }
    }
    pub fn execute(&self, cpu: &mut CPU) {
        let source_value = cpu.registers.get_register_by_index(self.source_register);

        let result_value: u32;

        match self.shift_operation {
            ShiftOperation::LogicalShiftLeft => {
                result_value = logical_shift_left(source_value, self.immediate_value, cpu)
            }
            ShiftOperation::LogicalShiftRight => {
                result_value = logical_shift_right(source_value, self.immediate_value, cpu)
            }
            ShiftOperation::ArithmeticShiftRight => {
                result_value = arithmetic_shift_right(source_value, self.immediate_value, cpu)
            }
        }

        cpu.registers
            .set_register_by_index(self.destination_register, result_value);

        cpu.registers.increment_program_counter();
    }
}

impl fmt::Debug for MoveShiftedRegister {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Move Shifted Register")
            .field("Shift Operation", &self.shift_operation)
            .field(
                "Immediate Value",
                &format_args!("0x{:02X}", &self.immediate_value),
            )
            .field("Source Register", &self.source_register)
            .field("Destination Register", &self.destination_register)
            .finish()
    }
}
