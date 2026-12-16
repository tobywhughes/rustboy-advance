use std::fmt;

use crate::{
    bus::Bus,
    cpu::cpu::CPU,
    instruction::{
        branch::Branch, data_processing::DataProcessing, single_data_transfer::SingleDataTransfer,
    },
    opcode::Opcode,
};

pub enum Instruction {
    Branch(Branch),
    DataProcessing(DataProcessing),
    SingleDataTransfer(SingleDataTransfer),
    Unimplemented,
}

impl Instruction {
    pub fn from_opcode(opcode: Opcode) -> Instruction {
        let opcode_triple: u32 = (opcode >> 25) & 0x7;

        match opcode_triple {
            0b101 => Instruction::Branch(Branch::from_opcode(opcode)),
            0b001 => Instruction::DataProcessing(DataProcessing::from_opcode(opcode)),
            0b010 => Instruction::SingleDataTransfer(SingleDataTransfer::from_opcode(opcode)),
            _ => {
                // println!("Unimplemented Triple: 0b{:03b}", opcode_triple);
                Instruction::Unimplemented
            }
        }
    }

    pub fn execute(&self, bus: &mut Bus, cpu: &mut CPU) -> bool {
        // Kinda silly, but I'll figure out something I like later
        let mut is_error = false;

        match self {
            Self::Branch(branch) => branch.execute(cpu),
            Self::DataProcessing(data_processing) => data_processing.execute(cpu),
            Self::SingleDataTransfer(single_data_transfer) => {
                single_data_transfer.execute(bus, cpu)
            }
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
            Self::SingleDataTransfer(single_data_transfer) => {
                write!(f, "{:#?}", single_data_transfer)
            }
            Self::Unimplemented => write!(f, "Unimplemented"),
        }
    }
}
