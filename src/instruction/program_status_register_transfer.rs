// enum DataProcessingOpcode {
//     Move,
//     Unimplemented,
//     //1101
// }

// impl DataProcessingOpcode {
//     fn from_opcode(opcode: Opcode) -> Self {
//         let data_processing_opcode: u32 = (opcode >> 21) & 0xF;
//         match data_processing_opcode {
//             0b1101 => DataProcessingOpcode::Move,
//             _ => DataProcessingOpcode::Unimplemented,
//         }
//     }
// }

// impl fmt::Debug for DataProcessingOpcode {
//     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
//         match self {
//             Self::Move => write!(f, "Move"),
//             Self::Unimplemented => write!(f, "Unimplemented"),
//         }
//     }
// }

use std::fmt;

use crate::{bitwise::bit, bus::Bus, condition::ConditionCode, cpu::cpu::CPU, opcode::Opcode};

pub struct ProgramStatusRegisterTransfer {
    condition: ConditionCode,
    is_move_to_status: bool,
    is_immediate_msr: bool,
    is_spsr_transfer: bool,
    source_register: usize,
    destination_register: usize,
    immediate_value: u8,
    immediate_value_shift: u8,
}
impl ProgramStatusRegisterTransfer {
    pub fn from_opcode(opcode: Opcode) -> Self {
        Self {
            condition: ConditionCode::from_opcode(opcode),
            is_move_to_status: bit(opcode.into(), 21),
            is_immediate_msr: bit(opcode.into(), 25),
            is_spsr_transfer: bit(opcode.into(), 22),
            source_register: (opcode.0 & 0xF) as usize,
            destination_register: ((opcode.0 >> 12) & 0xF) as usize,
            immediate_value: (opcode.0 & 0xFF) as u8,
            immediate_value_shift: ((opcode.0 >> 8) & 0xF) as u8,
        }
    }

    pub fn execute(&self, cpu: &mut CPU) {
        if !self.condition.always() {
            todo!("condition codes handling not yet implemented")
        }

        if self.is_immediate_msr {
            unimplemented!("immediate msr");
        } else if self.is_spsr_transfer {
            unimplemented!("spsr transfer")
        }

        if self.is_move_to_status {
            let source_value = cpu.registers.get_register_by_index(self.source_register);

            cpu.registers.set_cpsr(source_value);
        } else {
            unimplemented!("mrs");
        }

        cpu.registers.increment_program_counter();
    }
}

impl fmt::Debug for ProgramStatusRegisterTransfer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let move_type = if self.is_move_to_status { "MSR" } else { "MRS" };

        let mut debug_struct = f.debug_struct(&move_type);
        let mut debug_struct_fields = debug_struct
            .field("Condition", &self.condition)
            .field("SPSR Transfer", &self.is_spsr_transfer);

        if self.is_move_to_status {
            if self.is_immediate_msr {
                debug_struct_fields = debug_struct_fields
                    .field(
                        "Immediate Value",
                        &format_args!("0x{:02X}", &self.immediate_value),
                    )
                    .field("Immediate Value Shift", &self.immediate_value_shift);
            } else {
                debug_struct_fields =
                    debug_struct_fields.field("Source Register", &self.source_register);
            }
        } else {
            debug_struct_fields =
                debug_struct_fields.field("Destination Register", &self.destination_register);
        }

        debug_struct_fields.finish()
    }
}
