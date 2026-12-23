use std::fmt;

use crate::{bitwise::bit, bus::Bus, cpu::cpu::CPU, opcode::ThumbCode};

pub struct StackPointerRelativeTransfer {
    is_load: bool,
    offset: u32,
    transfer_register: usize,
}

impl StackPointerRelativeTransfer {
    pub fn from_thumbcode(thumbcode: ThumbCode) -> Self {
        Self {
            is_load: bit(thumbcode, 11),
            transfer_register: ((thumbcode >> 8) & 0x7) as usize,
            offset: (thumbcode & 0xFF) as u32,
        }
    }

    pub fn execute(&self, bus: &mut Bus, cpu: &mut CPU) {
        let offset_value = self.offset << 2;
        let stack_pointer_value = cpu.registers.get_register_by_index(13);

        let transfer_address = stack_pointer_value.wrapping_add(offset_value);

        if self.is_load {
            let load_value = bus.read_u32(transfer_address as usize);

            cpu.registers
                .set_register_by_index(self.transfer_register, load_value);
        } else {
            let store_value = cpu.registers.get_register_by_index(self.transfer_register);

            bus.write_u32(transfer_address as usize, store_value);
        }

        cpu.registers.increment_program_counter();
    }
}

impl fmt::Debug for StackPointerRelativeTransfer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let transfer_type = if self.is_load { "Load" } else { "Store" };

        f.debug_struct("SP-Relative Transfer")
            .field("Transfer Type", &transfer_type)
            .field("Offset", &format_args!("0x{:02X}", &self.offset))
            .field("Transfer Register", &self.transfer_register)
            .finish()
    }
}
