use crate::{
    bus::Bus,
    cpu::cpu::CPU,
    instruction::{self, Instruction},
    opcode::Opcode,
};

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

    pub fn run(&mut self) {
        loop {
            // FETCH!
            let opcode = self.fetch_opcode();

            // SOME TEMP DEBUG
            println!("PC: 0x{:08X}", self.cpu.registers.program_counter());
            println!("{:#?}", opcode);

            // DECODE!
            let instruction = Instruction::from_opcode(opcode);

            let is_error = instruction.execute(&mut self.cpu);

            if is_error {
                // println!("{:#?}", opcode);
                self.halt();
            }
        }
    }

    pub fn halt(&self) {
        println!("PC: 0x{:08X}", self.cpu.registers.program_counter());

        panic!("HALT")
    }
}
