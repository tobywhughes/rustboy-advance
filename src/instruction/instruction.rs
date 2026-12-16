use std::fmt;

use crate::{
    cpu::cpu::CPU,
    instruction::{
        branch::Branch,
        data_processing::{self, DataProcessing},
    },
    opcode::Opcode,
};

pub enum Instruction {
    Branch(Branch),
    DataProcessing(DataProcessing),
    Unimplemented,
}

impl Instruction {
    pub fn from_opcode(opcode: Opcode) -> Instruction {
        let opcode_triple: u32 = (opcode >> 25) & 0x7;

        match opcode_triple {
            0b101 => Instruction::Branch(Branch::from_opcode(opcode)),
            0b001 => Instruction::DataProcessing(DataProcessing::from_opcode(opcode)),
            _ => Instruction::Unimplemented,
        }
    }

    pub fn execute(&self, cpu: &mut CPU) -> bool {
        // Kinda silly, but I'll figure out something I like later
        let mut is_error = false;

        match self {
            Self::Branch(branch) => branch.execute(cpu),
            Self::DataProcessing(data_processing) => data_processing.execute(cpu),
            Self::Unimplemented => is_error = true,
        };

        is_error
    }
}

impl fmt::Debug for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Branch(branch) => write!(f, "{:#?}", branch),
            Self::DataProcessing(branch) => write!(f, "{:#?}", branch),
            Self::Unimplemented => write!(f, "Unimplemented"),
        }
    }
}
