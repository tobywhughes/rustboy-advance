use std::fmt;

use crate::{condition::ConditionCode, cpu::cpu::CPU, opcode::Opcode};

enum DataProcessingOpcode {
    Move,
    Add,
    Unimplemented,
    //1101
}

impl DataProcessingOpcode {
    fn from_opcode(opcode: Opcode) -> Self {
        let data_processing_opcode: u32 = (opcode >> 21) & 0xF;

        match data_processing_opcode {
            0b1101 => DataProcessingOpcode::Move,
            0b0100 => DataProcessingOpcode::Add,
            _ => DataProcessingOpcode::Unimplemented,
        }
    }
}

impl fmt::Debug for DataProcessingOpcode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Move => write!(f, "Move"),
            Self::Add => write!(f, "Add"),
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
        if !self.condition.evaluate(cpu) {
            cpu.registers.increment_program_counter();
            return;
        }

        if self.set_condition_codes {
            unimplemented!("Condition code setting unimplemented")
        }

        let value: u32;

        if self.is_immediate {
            value =
                (self.immediate_value as u32).rotate_right(self.immediate_value_shift as u32 * 2)
        } else {
            unimplemented!("Secondary operand data processing unimplementerd")
        }

        match self.processing_opcode {
            DataProcessingOpcode::Move => {
                cpu.registers
                    .set_register_by_index(self.destination_register, value);
            }
            DataProcessingOpcode::Add => {
                let result_value = cpu
                    .registers
                    .get_register_by_index(self.primary_operand_register)
                    .wrapping_add(value);

                cpu.registers
                    .set_register_by_index(self.destination_register, result_value);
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
        let mut debug_struct = f.debug_struct("Data Processing");
        let mut debug_struct_fields = debug_struct
            .field("Condition", &self.condition)
            .field("Set Condition Codes", &self.set_condition_codes)
            .field("Processing Opcode", &self.processing_opcode)
            .field("Primary Operand Register", &self.primary_operand_register)
            .field("Destination Register", &self.destination_register);

        if self.is_immediate {
            debug_struct_fields = debug_struct_fields
                .field(
                    "Immediate Value",
                    &format_args!("0x{:02X}", &self.immediate_value),
                )
                .field("Immediate Value Shift", &self.immediate_value_shift);
        } else {
            debug_struct_fields = debug_struct_fields
                .field(
                    "Secondary Operand Register",
                    &self.secondary_operand_register,
                )
                .field("Secondary Operand Shift", &self.secondary_operand_shift);
        }

        debug_struct_fields.finish()
    }
}
