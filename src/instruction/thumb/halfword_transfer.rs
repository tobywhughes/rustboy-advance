use std::fmt;

use crate::{bitwise::bit, bus::Bus, cpu::cpu::CPU, opcode::ThumbCode};

pub struct HalfwordTransfer {
    is_load: bool,
    offset: u32,
    base_register: usize,
    transfer_register: usize,
}

impl HalfwordTransfer {
    pub fn from_thumbcode(thumbcode: ThumbCode) -> Self {
        Self {
            is_load: bit(thumbcode, 11),
            offset: ((thumbcode >> 6) & 0x1F) as u32,
            base_register: ((thumbcode >> 3) & 0x7) as usize,
            transfer_register: (thumbcode & 0x7) as usize,
        }
    }

    pub fn execute(&self, bus: &mut Bus, cpu: &mut CPU) {
        let transfer_address = cpu
            .registers
            .get_register_by_index(self.base_register)
            .wrapping_add(self.offset << 1);

        if self.is_load {
            let rotation = (transfer_address & 1) * 8;
            let load_value =
                (bus.read_u16(transfer_address as usize) as u32).rotate_right(rotation);

            cpu.registers
                .set_register_by_index(self.transfer_register, load_value);
        } else {
            let store_value = cpu.registers.get_register_by_index(self.transfer_register) as u16;

            bus.write_u16(transfer_address as usize, store_value);
        }

        cpu.registers.increment_program_counter();
    }
}

impl fmt::Debug for HalfwordTransfer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let transfer_type = if self.is_load { "Load" } else { "Store" };

        f.debug_struct("Halfword Transfer")
            .field("Transfer Type", &transfer_type)
            .field("Offset", &format_args!("0x{:02X}", &self.offset))
            .field("Base Register", &self.base_register)
            .field("Transfer Register", &self.transfer_register)
            .finish()
    }
}
