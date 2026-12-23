use std::fmt;

use crate::{bitwise::bit, cpu::cpu::CPU, opcode::ThumbCode};

#[derive(PartialEq)]
enum Operation {
    Add,
    Compare,
    Move,
    BranchExchange,
}

impl Operation {
    fn from_thumbcode(thumbcode: ThumbCode) -> Self {
        let data_processing_opcode = (thumbcode >> 8) & 0x3;

        match data_processing_opcode {
            0b00 => Operation::Add,
            0b01 => Operation::Compare,
            0b10 => Operation::Move,
            0b11 => Operation::BranchExchange,
            _ => unreachable!(),
        }
    }
}

impl fmt::Debug for Operation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Add => write!(f, "Add"),
            Self::Compare => write!(f, "Compare"),
            Self::Move => write!(f, "Move"),
            Self::BranchExchange => write!(f, "Branch Exchange"),
        }
    }
}
pub struct HiRegisterOperation {
    operation: Operation,
    is_hi_destination: bool,
    is_hi_source: bool,
    source_register: usize,
    destination_register: usize,
}

impl HiRegisterOperation {
    pub fn from_thumbcode(thumbcode: ThumbCode) -> Self {
        Self {
            operation: Operation::from_thumbcode(thumbcode),
            is_hi_destination: bit(thumbcode, 7),
            is_hi_source: bit(thumbcode, 6),
            source_register: ((thumbcode >> 3) & 0x7) as usize,
            destination_register: (thumbcode.0 & 0x7) as usize,
        }
    }

    pub fn execute(&self, cpu: &mut CPU) {
        let source_value = if self.is_hi_source {
            cpu.registers
                .get_register_by_index(self.source_register + 8)
        } else {
            cpu.registers.get_register_by_index(self.source_register)
        };

        let destination_register = if self.is_hi_destination {
            self.destination_register + 8
        } else {
            self.destination_register
        };

        let destination_value = cpu.registers.get_register_by_index(destination_register);

        match self.operation {
            Operation::BranchExchange => {
                let is_thumb_state = bit(source_value, 0);

                cpu.registers
                    .current_program_status_register
                    .write_thumnb_state(is_thumb_state);

                cpu.registers.set_program_counter(source_value);
                return;
            }
            Operation::Add if destination_register == 15 => {
                cpu.registers
                    .set_program_counter(destination_value.wrapping_add(source_value));
                return;
            }
            Operation::Add => {
                cpu.registers.set_register_by_index(
                    destination_register,
                    destination_value.wrapping_add(source_value),
                );
            }
            Operation::Move if destination_register == 15 => {
                cpu.registers.set_program_counter(source_value);
                return;
            }
            Operation::Move => {
                cpu.registers
                    .set_register_by_index(destination_register, source_value);
            }
            _ => unimplemented!("{:#?}", self),
        }

        cpu.registers.increment_program_counter();
    }
}

impl fmt::Debug for HiRegisterOperation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Hi Register Operation")
            .field("Operation", &self.operation)
            .field("Hi Source", &self.is_hi_source)
            .field("Source Register", &self.source_register)
            .field("Hi Destination", &self.is_hi_destination)
            .field("Destination Register", &self.destination_register)
            .finish()
    }
}
