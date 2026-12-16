use std::fmt;

use crate::{condition::ConditionCode, cpu::cpu::CPU, opcode::Opcode};

enum DataProcessingOpcode {
    Move,
    Unimplemented,
    //1101
}

impl DataProcessingOpcode {
    fn from_opcode(opcode: Opcode) -> Self {
        let data_processing_opcode: u32 = (opcode >> 21) & 0xF;
        match data_processing_opcode {
            0b1101 => DataProcessingOpcode::Move,
            _ => DataProcessingOpcode::Unimplemented,
        }
    }
}

impl fmt::Debug for DataProcessingOpcode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Move => write!(f, "Move"),
            Self::Unimplemented => write!(f, "Unimplemented"),
        }
    }
}

pub struct DataProcessing {
    condition: ConditionCode,
    is_immediate: bool,
    processing_opcode: DataProcessingOpcode,
    set_condition_codes: bool,
    primary_operand_register: usize,
    secondary_operand_register: usize,
    destination_register: usize,
    immediate_value: u8,
    secondary_operand_shift: u8,
    immediate_value_shift: u8,
}

impl DataProcessing {
    pub fn from_opcode(opcode: Opcode) -> Self {
        Self {
            condition: ConditionCode::from_opcode(opcode),
            is_immediate: (opcode.0 & 0x02000000) > 0,
            processing_opcode: DataProcessingOpcode::from_opcode(opcode),
            set_condition_codes: (opcode.0 & 0x00100000) > 0,
            primary_operand_register: ((opcode.0 >> 16) & 0xF) as usize,
            secondary_operand_register: (opcode.0 & 0xF) as usize,
            destination_register: ((opcode.0 >> 12) & 0xF) as usize,
            immediate_value: (opcode.0 & 0xFF) as u8,
            secondary_operand_shift: ((opcode.0 >> 4) & 0xFF) as u8,
            immediate_value_shift: ((opcode.0 >> 8) & 0xF) as u8,
        }
    }

    pub fn execute(&self, cpu: &mut CPU) {
        if !self.condition.always() {
            todo!("Branch condition codes handling not yet implemented")
        }

        if self.set_condition_codes {
            unimplemented!("Condition code setting unimplemented")
        }

        let mut value: u32;

        if !self.is_immediate {
            unimplemented!("Secondary operand data processing unimplementerd")
        } else {
            value = (self.immediate_value as u32) << (self.immediate_value_shift * 2)
        }

        match self.processing_opcode {
            DataProcessingOpcode::Move => {
                cpu.registers
                    .set_register_by_index(self.destination_register, value);
            }
            _ => {
                unimplemented!("Data Processing unimplemented");
            }
        }

        cpu.registers.increment_program_counter();
    }
}

impl fmt::Debug for DataProcessing {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.is_immediate {
            f.debug_struct("Data Processing")
                .field("Condition", &self.condition)
                .field("Set Condition Codes", &self.set_condition_codes)
                .field("Processing Opcode", &self.processing_opcode)
                .field("Primary Operand Register", &self.primary_operand_register)
                .field("Immediate Value", &self.immediate_value)
                .field("Destination Register", &self.destination_register)
                .field("Immediate Value Shift", &self.immediate_value_shift)
                .finish()
        } else {
            f.debug_struct("Data Processing")
                .field("Condition", &self.condition)
                .field("Set Condition Codes", &self.set_condition_codes)
                .field("Processing Opcode", &self.processing_opcode)
                .field("Primary Operand Register", &self.primary_operand_register)
                .field(
                    "Secondary Operand Register",
                    &self.secondary_operand_register,
                )
                .field("Destination Register", &self.destination_register)
                .field("Secondary Operand Shift", &self.secondary_operand_shift)
                .finish()
        }
    }
}
