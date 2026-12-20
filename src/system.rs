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

#[derive(Debug)]
enum FetchedOpcode {
    Arm(Opcode),
    Thumb(ThumbCode),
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
            let fetched_opcode: FetchedOpcode;
            let is_error: bool;

            let is_thumb_mode = self
                .cpu
                .registers
                .current_program_status_register
                .is_thumb_mode();

            // Temp Debug
            // println!("PC: 0x{:08X}", self.cpu.registers.program_counter());
            // println!("{:#?}", thumbcode);

            fetched_opcode = if is_thumb_mode {
                FetchedOpcode::Thumb(self.fetch_thumbcode())
            } else {
                FetchedOpcode::Arm(self.fetch_opcode())
            };

            is_error = match fetched_opcode {
                FetchedOpcode::Thumb(thumbcode) => ThumbInstruction::from_thumbcode(thumbcode)
                    .execute(&mut self.bus, &mut self.cpu),
                FetchedOpcode::Arm(opcode) => {
                    Instruction::from_opcode(opcode).execute(&mut self.bus, &mut self.cpu)
                }
            };

            if is_error {
                println!("PC: 0x{:08X}", self.cpu.registers.program_counter());
                println!("{:#?}", fetched_opcode);
                self.halt();
            }
        }
    }

    pub fn halt(&self) {
        println!("{:#?}", self.cpu.registers);

        panic!("HALT")
    }
}
