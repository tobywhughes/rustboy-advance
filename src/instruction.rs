use std::fmt;

use crate::{address::Offset, condition::ConditionCode, opcode::Opcode};

pub struct Branch {
    condition: ConditionCode,
    link: bool,
    offset: Offset,
}

impl Branch {
    pub fn from_opcode(opcode: Opcode) -> Branch {
        Branch {
            condition: ConditionCode::from_opcode(opcode),
            link: (opcode.0 & 0x01000000) > 0,
            offset: Offset::from_opcode(opcode),
        }
    }
}

impl fmt::Debug for Branch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Branch")
            .field("Condition", &self.condition)
            .field("Link", &self.link)
            .field("Offset", &self.offset)
            .finish()
    }
}

pub enum Instruction {
    Branch(Branch),
    Unimplemented,
}

impl Instruction {
    pub fn from_opcode(opcode: Opcode) -> Instruction {
        let opcode_triple: u32 = (opcode >> 25) & 0x7;

        match opcode_triple {
            0b101 => Instruction::Branch(Branch::from_opcode(opcode)),
            _ => Instruction::Unimplemented,
        }
    }
}

impl fmt::Debug for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Branch(branch) => write!(f, "{:#?}", branch),
            Self::Unimplemented => write!(f, "Unimplemented"),
        }
    }
}
