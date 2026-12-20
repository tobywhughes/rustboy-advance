use crate::{
    bus::Bus,
    cpu::cpu::CPU,
    instruction::instruction::{Instruction, ThumbInstruction},
    opcode::{Opcode, ThumbCode},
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

    fn fetch_opcode(&self) -> Opcode {
        let current_program_counter = self.cpu.registers.program_counter();
        let opcode_value: u32 = self.bus.read_u32(current_program_counter as usize);

        Opcode(opcode_value)
    }

    fn fetch_thumbcode(&self) -> ThumbCode {
        let current_program_counter = self.cpu.registers.program_counter();
        let thumbcode_value: u16 = self.bus.read_u16(current_program_counter as usize);

        ThumbCode(thumbcode_value)
    }

    pub fn run(&mut self) {
        loop {
            let is_error: bool;

            if self
                .cpu
                .registers
                .current_program_status_register
                .is_thumb_mode()
            {
                let thumbcode = self.fetch_thumbcode();

                // Temp Debug
                // println!("PC: 0x{:08X}", self.cpu.registers.program_counter());
                // println!("{:#?}", thumbcode);

                let thumb_instruction = ThumbInstruction::from_thumbcode(thumbcode);

                is_error = thumb_instruction.execute(&mut self.bus, &mut self.cpu);
            } else {
                // FETCH!
                let opcode = self.fetch_opcode();

                // SOME TEMP DEBUG
                // println!("PC: 0x{:08X}", self.cpu.registers.program_counter());
                // println!("{:#?}", opcode);

                // DECODE!
                let instruction = Instruction::from_opcode(opcode);

                is_error = instruction.execute(&mut self.bus, &mut self.cpu);
            }

            if is_error {
                // println!("{:#?}", opcode);
                self.halt();
            }
        }
    }

    pub fn halt(&self) {
        println!("{:#?}", self.cpu.registers);

        panic!("HALT")
    }
}
