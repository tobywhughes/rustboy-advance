use std::{fmt, ops::Shl};

use crate::{bitwise::bit, bus::Bus, cpu::cpu::CPU, opcode::ThumbCode};

pub struct ImmediateOffsetTransfer {
    is_byte_transfer: bool,
    is_load: bool,
    offset: u32,
    base_register: usize,
    transfer_register: usize,
}

impl ImmediateOffsetTransfer {
    pub fn from_thumbcode(thumbcode: ThumbCode) -> Self {
        Self {
            is_byte_transfer: bit(thumbcode, 12),
            is_load: bit(thumbcode, 11),
            offset: ((thumbcode >> 6) & 0x1F) as u32,
            base_register: ((thumbcode >> 3) & 0x7) as usize,
            transfer_register: (thumbcode & 0x7) as usize,
        }
    }

    pub fn execute(&self, bus: &mut Bus, cpu: &mut CPU) {
        let base_value = cpu.registers.get_register_by_index(self.base_register);
        let offset_value = self.offset << (if self.is_byte_transfer { 0 } else { 2 });

        let offset_address = base_value.wrapping_add(offset_value) as usize;

        if self.is_load {
            let load_value: u32 = if self.is_byte_transfer {
                bus.read_u8(offset_address) as u32
            } else {
                bus.read_u32(offset_address)
            };

            cpu.registers
                .set_register_by_index(self.transfer_register, load_value);
        } else {
            let store_value = cpu.registers.get_register_by_index(self.transfer_register);

            if self.is_byte_transfer {
                bus.write_u8(offset_address, store_value as u8);
            } else {
                bus.write_u32(offset_address, store_value);
            }
        }

        cpu.registers.increment_program_counter();
    }
}

impl fmt::Debug for ImmediateOffsetTransfer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let transfer_type = if self.is_load { "Load" } else { "Store" };
        let transfer_size = if self.is_byte_transfer {
            "Byte"
        } else {
            "Word"
        };

        f.debug_struct("Immediate Offset Transfer")
            .field("Transfer Type", &transfer_type)
            .field("Transfer Size", &transfer_size)
            .field("Offset", &format_args!("0x{:02X}", &self.offset))
            .field("Base Register", &self.base_register)
            .field("Transfer Register", &self.transfer_register)
            .finish()
    }
}
