use std::fmt;

use crate::{bitwise::bit, bus::Bus, cpu::cpu::CPU, opcode::ThumbCode};

pub struct PushPopRegisters {
    is_pop: bool,
    include_pc_lr: bool,
    register_list_mask: u32,
}

impl PushPopRegisters {
    pub fn from_thumbcode(thumbcode: ThumbCode) -> Self {
        Self {
            is_pop: bit(thumbcode, 11),
            include_pc_lr: bit(thumbcode, 8),
            register_list_mask: (thumbcode & 0xFF),
        }
    }

    pub fn execute(&self, bus: &mut Bus, cpu: &mut CPU) {
        let transfer_size = (self.register_list_mask.count_ones() + self.include_pc_lr as u32) * 4;
        let current_stack_pointer = cpu.registers.get_register_by_index(13);

        let transfer_base = if self.is_pop {
            cpu.registers
                .set_register_by_index(13, current_stack_pointer.wrapping_add(transfer_size));

            current_stack_pointer
        } else {
            let transfer_base = current_stack_pointer.wrapping_sub(transfer_size);

            cpu.registers.set_register_by_index(13, transfer_base);

            transfer_base
        };

        let mut transfer_address = transfer_base & !0x3;

        for index in 0..8 {
            if bit(self.register_list_mask, index) {
                if self.is_pop {
                    let pop_value = bus.read_u32(transfer_address as usize);

                    cpu.registers
                        .set_register_by_index(index as usize, pop_value);
                } else {
                    let push_value = cpu.registers.get_register_by_index(index as usize);

                    bus.write_u32(transfer_address as usize, push_value);
                }

                transfer_address = transfer_address.wrapping_add(4);
            }
        }

        if self.include_pc_lr {
            if self.is_pop {
                let pop_value = bus.read_u32(transfer_address as usize);

                cpu.registers.set_program_counter(pop_value);
                return;
            } else {
                let push_value = cpu.registers.get_register_by_index(14);

                bus.write_u32(transfer_address as usize, push_value);
            }
        }

        cpu.registers.increment_program_counter();
    }
}

impl fmt::Debug for PushPopRegisters {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let transfer_type = if self.is_pop { "Pop" } else { "Push" };

        f.debug_struct("Push/Pop Registers")
            .field("Transfer Type", &transfer_type)
            .field("Include PC/LR", &self.include_pc_lr)
            .field(
                "Register List",
                &format_args!("0b{:08b}", &self.register_list_mask),
            )
            .finish()
    }
}
