use std::fmt;

use crate::{bus::Bus, condition::ConditionCode, cpu::cpu::CPU, opcode::Opcode};

pub struct SingleDataTransfer {
    condition: ConditionCode,
    is_offset_register: bool,
    is_pre_indexed: bool,
    is_offset_added: bool,
    is_byte_transfer: bool,
    is_write_back: bool,
    is_load: bool,
    base_register: usize,
    destination_register: usize,
    immediate_offset: u16,
    offset_register: usize,
    offset_shift: u8, // need to add offset register stuff
}

impl SingleDataTransfer {
    pub fn from_opcode(opcode: Opcode) -> Self {
        Self {
            condition: ConditionCode::from_opcode(opcode),
            is_offset_register: (opcode.0 & 0x02000000) > 0,
            is_pre_indexed: (opcode.0 & 0x01000000) > 0,
            is_offset_added: (opcode.0 & 0x00800000) > 0,
            is_byte_transfer: (opcode.0 & 0x00400000) > 0,
            is_write_back: (opcode.0 & 0x00200000) > 0,
            is_load: (opcode.0 & 0x00100000) > 0,
            base_register: ((opcode.0 >> 16) & 0xF) as usize,
            destination_register: ((opcode.0 >> 12) & 0xF) as usize,
            immediate_offset: (opcode.0 & 0xFFF) as u16,
            offset_register: (opcode.0 & 0xF) as usize,
            offset_shift: ((opcode.0 >> 4) & 0xFF) as u8,
        }
    }

    pub fn execute(&self, bus: &mut Bus, cpu: &mut CPU) {
        if !self.condition.evaluate(cpu) {
            cpu.registers.increment_program_counter();
            return;
        }

        if self.is_offset_register {
            unimplemented!("offset register handling unimplemented")
        }

        if self.is_write_back {
            unimplemented!("write-back unimplemented")
        }

        let mut transfer_base = cpu.registers.get_register_by_index(self.base_register);

        if self.is_pre_indexed {
            transfer_base = if self.is_offset_added {
                transfer_base.wrapping_add(self.immediate_offset as u32)
            } else {
                transfer_base.wrapping_sub(self.immediate_offset as u32)
            }
        } else {
            unimplemented!("post index unimplemented")
        }

        if self.is_load {
            let load_value = if self.is_byte_transfer {
                bus.read_u8(transfer_base) as u32
            } else {
                bus.read_u32(transfer_base)
            };

            cpu.registers
                .set_register_by_index(self.destination_register, load_value);
        } else {
            let store_value = cpu
                .registers
                .get_register_by_index(self.destination_register);

            if self.is_byte_transfer {
                bus.write_u8(transfer_base, store_value as u8)
            } else {
                bus.write_u32(transfer_base, store_value);
            }
        }

        cpu.registers.increment_program_counter();
    }
}

impl fmt::Debug for SingleDataTransfer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let transfer_size = if self.is_byte_transfer {
            "Byte"
        } else {
            "Word"
        };

        let transfer_type = if self.is_load {
            "Single Data Transfer (Load)"
        } else {
            "Single Data Transfer (Store)"
        };

        let mut debug_struct = f.debug_struct(&transfer_type);
        let mut debug_struct_fields = debug_struct
            .field("Condition", &self.condition)
            .field("Offset Register", &self.is_offset_register)
            .field("Pre-Indexed", &self.is_pre_indexed)
            .field("Offset Added", &self.is_offset_added)
            .field("Transfer Size", &transfer_size)
            .field("Write-Back", &self.is_write_back)
            .field("Base Register", &self.base_register)
            .field("Destination Register", &self.destination_register);

        if self.is_offset_register {
            debug_struct_fields = debug_struct_fields
                .field("Offset Register", &self.offset_register)
                .field("Offset Shift", &self.offset_shift)
        } else {
            debug_struct_fields = debug_struct_fields.field(
                "Immediate Offset",
                &format_args!("0x{:03X}", &self.immediate_offset),
            )
        }

        debug_struct_fields.finish()
    }
}
