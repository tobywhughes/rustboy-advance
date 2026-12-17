// ARM7TDMI Instruction Set: https://vision.gel.ulaval.ca/~jflalonde/cours/1001/h17/docs/arm-instructionset.pdf

use core::fmt;
use std::ops::{Shl, Shr};

use crate::instruction::instruction::Instruction;

#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct Opcode(pub u32);

impl From<Opcode> for u32 {
    fn from(opcode: Opcode) -> u32 {
        opcode.0
    }
}

impl Shr<u32> for Opcode {
    type Output = u32;

    fn shr(self, rhs: u32) -> u32 {
        self.0 >> rhs
    }
}

impl Shl<u32> for Opcode {
    type Output = u32;

    fn shl(self, rhs: u32) -> u32 {
        self.0 << rhs
    }
}

impl Opcode {
    pub fn from_le_bytes(entry_array: [u8; 4]) -> Opcode {
        Opcode(u32::from_le_bytes(entry_array))
    }
}

impl fmt::Debug for Opcode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Opcode")
            .field("Value", &format_args!("0x{:08X}", self.0))
            .field("Binary", &format_args!("0b{:032b}", self.0))
            .field("Instruction", &Instruction::from_opcode(*self))
            .finish()

        // write!(f, "0x{:08X} - 0b{:032b}", self.0, self.0)
    }
}
