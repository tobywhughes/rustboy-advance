use crate::{bus::Bus, cpu::cpu::CPU, opcode::Opcode};

pub struct System {
    cpu: CPU,
    bus: Bus,
}

impl System {
    pub fn boot(cartridge_file_path: String) -> Self {
        Self {
            cpu: CPU::default(),
            bus: Bus::initialize(cartridge_file_path),
        }
    }

    // Likely not to remain public, but currently testing things in main
    pub fn fetch_opcode(&self) -> Opcode {
        let current_program_counter = self.cpu.registers.program_counter();
        let opcode_value: u32 = self.bus.read_u32(current_program_counter);

        // Probably add increment PC here

        Opcode(opcode_value)
    }

    pub fn halt(&self) {
        // In practice probably some diagnostics
        panic!("HALT")
    }
}
