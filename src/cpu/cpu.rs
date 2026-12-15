use crate::cpu::registers::Registers;

pub struct CPU {
    pub registers: Registers,
}

impl CPU {
    pub fn new(registers: Registers) -> Self {
        Self { registers }
    }
}

impl Default for CPU {
    fn default() -> Self {
        Self::new(Registers::default())
    }
}
