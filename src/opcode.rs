// ARM7TDMI Instruction Set: https://vision.gel.ulaval.ca/~jflalonde/cours/1001/h17/docs/arm-instructionset.pdf

use core::fmt;
use std::ops::{BitAnd, Shl, Shr};

use crate::{
    condition::ConditionCode,
    instruction::instruction::{Instruction, ThumbInstruction},
};

#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct Opcode(pub u32);

impl From<Opcode> for u32 {
    fn from(opcode: Opcode) -> u32 {
        opcode.0
    }
}

impl From<Opcode> for u64 {
    fn from(opcode: Opcode) -> u64 {
        opcode.0 as u64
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

impl BitAnd<u32> for Opcode {
    type Output = u32;

    fn bitand(self, rhs: u32) -> Self::Output {
        self.0 & rhs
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
            .field("Condition", &ConditionCode::from_opcode(*self))
            .field("Instruction", &Instruction::from_opcode(*self))
            .finish()

        // write!(f, "0x{:08X} - 0b{:032b}", self.0, self.0)
    }
}

#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct ThumbCode(pub u16);

impl From<ThumbCode> for u16 {
    fn from(thumbcode: ThumbCode) -> u16 {
        thumbcode.0
    }
}

impl From<ThumbCode> for u64 {
    fn from(thumbcode: ThumbCode) -> u64 {
        thumbcode.0 as u64
    }
}

impl Shr<u32> for ThumbCode {
    type Output = u16;

    fn shr(self, rhs: u32) -> u16 {
        self.0 >> rhs
    }
}

impl Shl<u32> for ThumbCode {
    type Output = u16;

    fn shl(self, rhs: u32) -> u16 {
        self.0 << rhs
    }
}

impl BitAnd<u32> for ThumbCode {
    type Output = u32;

    fn bitand(self, rhs: u32) -> Self::Output {
        self.0 as u32 & rhs
    }
}

impl ThumbCode {
    pub fn from_le_bytes(entry_array: [u8; 2]) -> Self {
        Self(u16::from_le_bytes(entry_array))
    }
}

impl fmt::Debug for ThumbCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Thumb Opcode")
            .field("Value", &format_args!("0x{:04X}", self.0))
            .field("Binary", &format_args!("0b{:016b}", self.0))
            .field("Instruction", &ThumbInstruction::from_thumbcode(*self))
            // .field("Instruction", &Instruction::from_opcode(*self))
            .finish()

        // write!(f, "0x{:08X} - 0b{:032b}", self.0, self.0)
    }
}
