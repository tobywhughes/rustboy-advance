use std::fmt;

use crate::{
    bus::Bus,
    cpu::cpu::CPU,
    opcode::{Opcode, ThumbCode},
};

pub struct ProgramCounterRelativeLoad {
    destination_register: usize,
    immediate_value: u32,
}

impl ProgramCounterRelativeLoad {
    pub fn from_thumbcode(thumbcode: ThumbCode) -> Self {
        Self {
            destination_register: ((thumbcode.0 >> 8) & 0x7) as usize,
            immediate_value: (thumbcode.0 & 0xFF) as u32,
        }
    }

    pub fn execute(&self, bus: &mut Bus, cpu: &mut CPU) {
        let address =
            (cpu.registers.get_register_by_index(15) & !0x3).wrapping_add(self.immediate_value * 4);

        let value = bus.read_u32(address);

        cpu.registers
            .set_register_by_index(self.destination_register, value);

        cpu.registers.increment_program_counter();
    }
}

impl fmt::Debug for ProgramCounterRelativeLoad {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PC-Relative Load")
            .field("Destination Register", &self.destination_register)
            .field(
                "Immediate Value",
                &format_args!("0x{:02X}", &self.immediate_value),
            )
            .finish()
    }
}
