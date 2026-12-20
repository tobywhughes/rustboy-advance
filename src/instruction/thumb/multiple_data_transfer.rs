use std::fmt;

use crate::{bitwise::bit, bus::Bus, cpu::cpu::CPU, opcode::ThumbCode};

pub struct MultipleDataTransfer {
    is_load: bool,
    base_address_register: usize,
    register_list_mask: u32,
}

impl MultipleDataTransfer {
    pub fn from_thumbcode(thumbcode: ThumbCode) -> Self {
        Self {
            is_load: bit(thumbcode, 11),
            base_address_register: ((thumbcode >> 8) & 0x7) as usize,
            register_list_mask: (thumbcode.0 & 0xFF) as u32,
        }
    }

    pub fn execute(&self, bus: &mut Bus, cpu: &mut CPU) {
        let base_address = cpu
            .registers
            .get_register_by_index(self.base_address_register);

        let mut is_first: bool = true;

        let mut transfer_address = base_address & !0x3;

        let rlist_size = self.register_list_mask.count_ones();

        let final_transfer_address = base_address.wrapping_add(rlist_size * 4);

        // Weird GBA behavior
        if rlist_size == 0 {
            if self.is_load {
                let load_value = bus.read_u32(transfer_address as usize);
                cpu.registers.set_program_counter(load_value);
            } else {
                let store_value = cpu.registers.get_register_by_index(15).wrapping_add(2);
                bus.write_u32(transfer_address as usize, store_value);
                cpu.registers.increment_program_counter();
            }

            cpu.registers
                .set_register_by_index(self.base_address_register, base_address.wrapping_add(0x40));

            return;
        }

        for register_index in 0..8 {
            if bit(self.register_list_mask, register_index) {
                if self.is_load {
                    if is_first {
                        cpu.registers.set_register_by_index(
                            self.base_address_register,
                            final_transfer_address,
                        );

                        is_first = false
                    }

                    let load_value = bus.read_u32(transfer_address as usize);

                    cpu.registers
                        .set_register_by_index(register_index as usize, load_value);
                } else {
                    let store_value = cpu.registers.get_register_by_index(register_index as usize);

                    bus.write_u32(transfer_address as usize, store_value);

                    if is_first {
                        cpu.registers.set_register_by_index(
                            self.base_address_register,
                            final_transfer_address,
                        );
                        is_first = false;
                    }
                }

                transfer_address = transfer_address.wrapping_add(4);
            }
        }

        cpu.registers.increment_program_counter();
    }
}

impl fmt::Debug for MultipleDataTransfer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let transfer_type = if self.is_load { "Load" } else { "Store" };

        f.debug_struct("Multiple Data Transfer")
            .field("Transfer Type", &transfer_type)
            .field("Base Address Register", &self.base_address_register)
            .field(
                "Register List",
                &format_args!("0b{:08b}", &self.register_list_mask),
            )
            .finish()
    }
}
