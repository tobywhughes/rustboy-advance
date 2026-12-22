use crate::{
    bus::Bus,
    cpu::cpu::CPU,
    instruction::instruction::{Instruction, ThumbInstruction},
    opcode::{Opcode, ThumbCode},
};

pub struct System {
    pub cpu: CPU,
    pub bus: Bus,

    // State
    pub current_opcode: FetchedOpcode,
    pub is_error: bool,
}

#[derive(Debug)]
pub enum FetchedOpcode {
    Arm(Opcode),
    Thumb(ThumbCode),
}

impl System {
    pub fn boot(cartridge_file_path: String) -> Self {
        Self {
            cpu: CPU::default(),
            bus: Bus::initialize(cartridge_file_path),
            current_opcode: FetchedOpcode::Arm(Opcode(0)),
            is_error: false,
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

    pub fn step(&mut self) {
        let is_thumb_mode = self
            .cpu
            .registers
            .current_program_status_register
            .is_thumb_mode();

        // Temp Debug
        // println!("PC: 0x{:08X}", self.cpu.registers.program_counter());

        self.current_opcode = if is_thumb_mode {
            FetchedOpcode::Thumb(self.fetch_thumbcode())
        } else {
            FetchedOpcode::Arm(self.fetch_opcode())
        };

        self.is_error = match self.current_opcode {
            FetchedOpcode::Thumb(thumbcode) => {
                ThumbInstruction::from_thumbcode(thumbcode).execute(&mut self.bus, &mut self.cpu)
            }
            FetchedOpcode::Arm(opcode) => {
                Instruction::from_opcode(opcode).execute(&mut self.bus, &mut self.cpu)
            }
        };

        if self.is_error {
            println!("PC: 0x{:08X}", self.cpu.registers.program_counter());
            println!("{:#?}", self.current_opcode);
        }
    }
}
