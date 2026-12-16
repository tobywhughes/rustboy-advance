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
}

impl Default for Registers {
    fn default() -> Self {
        Self::new(0x0800_0000)
    }
}
