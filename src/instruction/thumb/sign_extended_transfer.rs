use std::fmt;

use crate::{
    bitwise::{bit, sign_extend},
    bus::Bus,
    cpu::cpu::CPU,
    opcode::ThumbCode,
};

pub struct SignExtendedTransfer {
    is_h_flag: bool,
    is_sign_extended: bool,
    offset_register: usize,
    base_register: usize,
    transfer_register: usize,
}

impl SignExtendedTransfer {
    pub fn from_thumbcode(thumbcode: ThumbCode) -> Self {
        Self {
            is_h_flag: bit(thumbcode, 11),
            is_sign_extended: bit(thumbcode, 10),
            offset_register: ((thumbcode >> 6) & 0x7) as usize,
            base_register: ((thumbcode >> 3) & 0x7) as usize,
            transfer_register: (thumbcode & 0x7) as usize,
        }
    }

    pub fn execute(&self, bus: &mut Bus, cpu: &mut CPU) {
        let base_address = cpu.registers.get_register_by_index(self.base_register);
        let offset_value = cpu.registers.get_register_by_index(self.offset_register);

        let transfer_address = base_address.wrapping_add(offset_value);

        if self.is_sign_extended {
            if self.is_h_flag {
                let load_value = if transfer_address & 1 != 0 {
                    sign_extend(bus.read_u8(transfer_address as usize) as u32, 16) as u32
                } else {
                    sign_extend(bus.read_u16(transfer_address as usize) as u32, 16) as u32
                };

                cpu.registers
                    .set_register_by_index(self.transfer_register, load_value);
            } else {
                let load_value =
                    sign_extend(bus.read_u8(transfer_address as usize) as u32, 8) as u32;

                cpu.registers
                    .set_register_by_index(self.transfer_register, load_value);
            }
        } else {
            if self.is_h_flag {
                let rotation = (transfer_address & 1) * 8;
                let load_value =
                    (bus.read_u16(transfer_address as usize) as u32).rotate_right(rotation);

                cpu.registers
                    .set_register_by_index(self.transfer_register, load_value);
            } else {
                let store_value = cpu.registers.get_register_by_index(self.transfer_register);

                bus.write_u16(transfer_address as usize, store_value as u16);
            }
        }

        cpu.registers.increment_program_counter();
    }
}

impl fmt::Debug for SignExtendedTransfer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let transfer_type = if self.is_h_flag {
            if self.is_sign_extended {
                "Load Sign-Extended Halfword"
            } else {
                "Load Halfword"
            }
        } else {
            if self.is_sign_extended {
                "Load Sign-Extended Byte"
            } else {
                "Store Halfword"
            }
        };

        f.debug_struct("Sign-Extended Transfer")
            .field("Transfer Type", &transfer_type)
            .field("H Flag", &self.is_h_flag)
            .field("Sign Extended", &self.is_sign_extended)
            .field("Offset Register", &self.offset_register)
            .field("Base Register", &self.base_register)
            .field("Transfer Register", &self.transfer_register)
            .finish()
    }
}
