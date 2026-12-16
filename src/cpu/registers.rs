use std::fmt;

const PC: usize = 15;

pub struct Registers {
    registers: [u32; 16], // Active Registers
}

impl Registers {
    pub fn new(pc: u32) -> Self {
        let mut registers = [0; 16];
        registers[PC] = pc;
        Self { registers }
    }

    pub fn program_counter(&self) -> u32 {
        self.registers[PC]
    }

    pub fn set_program_counter(&mut self, value: u32) {
        self.registers[PC] = value;
    }

    pub fn increment_program_counter(&mut self) {
        self.registers[PC] += 4;
    }

    pub fn set_register_by_index(&mut self, index: usize, value: u32) {
        self.registers[index] = value;
    }

    pub fn get_register_by_index(&mut self, index: usize) -> u32 {
        self.registers[index]
    }
}

impl Default for Registers {
    fn default() -> Self {
        Self::new(0x0800_0000)
    }
}

impl fmt::Debug for Registers {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Registers")
            .field("R0", &format_args!("0x{:08X}", self.registers[0]))
            .field("R1", &format_args!("0x{:08X}", self.registers[1]))
            .field("R2", &format_args!("0x{:08X}", self.registers[2]))
            .field("R3", &format_args!("0x{:08X}", self.registers[3]))
            .field("R4", &format_args!("0x{:08X}", self.registers[4]))
            .field("R5", &format_args!("0x{:08X}", self.registers[5]))
            .field("R6", &format_args!("0x{:08X}", self.registers[6]))
            .field("R7", &format_args!("0x{:08X}", self.registers[7]))
            .field("R8", &format_args!("0x{:08X}", self.registers[8]))
            .field("R9", &format_args!("0x{:08X}", self.registers[9]))
            .field("R10", &format_args!("0x{:08X}", self.registers[10]))
            .field("R11", &format_args!("0x{:08X}", self.registers[11]))
            .field("R12", &format_args!("0x{:08X}", self.registers[12]))
            .field("R13 (SP)", &format_args!("0x{:08X}", self.registers[13]))
            .field("R14 (LR)", &format_args!("0x{:08X}", self.registers[14]))
            .field("R15 (PC)", &format_args!("0x{:08X}", self.registers[15]))
            .finish()

        // write!(f, "0x{:08X} - 0b{:032b}", self.0, self.0)
    }
}
