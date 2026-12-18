use std::fmt::{self, write};

use crate::{
    bitwise::bit,
    bus::Bus,
    cpu::cpu::CPU,
    instruction::{
        branch::Branch,
        branch_exchange::{self, BranchAndExchange},
        data_processing::DataProcessing,
        program_status_register_transfer::{self, ProgramStatusRegisterTransfer},
        single_data_transfer::SingleDataTransfer,
        thumb::{
            conditional_branch::{self, ConditionalBranch},
            move_shifted_register::{self, MoveShiftedRegister},
            program_counter_relative_load::{self, ProgramCounterRelativeLoad},
        },
    },
    opcode::{Opcode, ThumbCode},
};

pub enum Instruction {
    Branch(Branch),
    DataProcessing(DataProcessing),
    SingleDataTransfer(SingleDataTransfer),
    ProgramStatusRegisterTransfer(ProgramStatusRegisterTransfer),
    BranchAndExchange(BranchAndExchange),
    Unimplemented,
}

impl Instruction {
    pub fn from_opcode(opcode: Opcode) -> Instruction {
        let opcode_triple: u32 = (opcode >> 25) & 0x7;

        match opcode_triple {
            0b101 => Instruction::Branch(Branch::from_opcode(opcode)),
            0b001 => Instruction::DataProcessing(DataProcessing::from_opcode(opcode)),
            0b010 => Instruction::SingleDataTransfer(SingleDataTransfer::from_opcode(opcode)),
            0b000 => {
                let processing_opcode = (opcode >> 21) & 0xF;
                let is_special_encoding =
                    !bit(opcode, 20) && (0b1000..=0b1011).contains(&processing_opcode);

                if (is_special_encoding) {
                    let is_psr = !bit(opcode, 4);
                    if is_psr {
                        Instruction::ProgramStatusRegisterTransfer(
                            ProgramStatusRegisterTransfer::from_opcode(opcode),
                        )
                    } else {
                        let is_bx = !bit(opcode, 7);
                        if is_bx {
                            Instruction::BranchAndExchange(BranchAndExchange::from_opcode(opcode))
                        } else {
                            Instruction::Unimplemented
                        }
                    }
                } else {
                    Instruction::DataProcessing(DataProcessing::from_opcode(opcode))
                }
            }
            _ => {
                println!("Unimplemented Triple: 0b{:03b}", opcode_triple);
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
            Self::ProgramStatusRegisterTransfer(program_status_register_transfer) => {
                program_status_register_transfer.execute(cpu)
            }
            Self::BranchAndExchange(branch_exchange) => branch_exchange.execute(cpu),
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
            Self::ProgramStatusRegisterTransfer(program_status_register_transfer) => {
                write!(f, "{:#?}", program_status_register_transfer)
            }
            Self::BranchAndExchange(branch_exchange) => write!(f, "{:#?}", branch_exchange),
            Self::Unimplemented => write!(f, "Unimplemented"),
        }
    }
}

pub enum ThumbInstruction {
    ProgramCounterRelativeLoad(ProgramCounterRelativeLoad),
    MoveShiftedRegister(MoveShiftedRegister),
    ConditionalBranch(ConditionalBranch),
    Unimplemented,
}

impl ThumbInstruction {
    pub fn from_thumbcode(thumbcode: ThumbCode) -> Self {
        let thumbcode_triple: u16 = (thumbcode >> 13) & 0x7;

        match thumbcode_triple {
            0b000 => {
                let is_addition_subtraction = ((thumbcode >> 11) & 0x3) == 0b11;

                if is_addition_subtraction {
                    ThumbInstruction::Unimplemented
                } else {
                    ThumbInstruction::MoveShiftedRegister(MoveShiftedRegister::from_thumbcode(
                        thumbcode,
                    ))
                }
            }
            0b010 => {
                let is_pc_relative = ((thumbcode >> 11) & 0x3) == 0b01;

                if is_pc_relative {
                    ThumbInstruction::ProgramCounterRelativeLoad(
                        ProgramCounterRelativeLoad::from_thumbcode(thumbcode),
                    )
                } else {
                    ThumbInstruction::Unimplemented
                }
            }
            0b110 => {
                let is_conditional_branch = bit(thumbcode, 12);

                if is_conditional_branch {
                    let is_software_interrupt = ((thumbcode >> 8) & 0xF) == 0xF;

                    if is_software_interrupt {
                        ThumbInstruction::Unimplemented
                    } else {
                        ThumbInstruction::ConditionalBranch(ConditionalBranch::from_thumbcode(
                            thumbcode,
                        ))
                    }
                } else {
                    ThumbInstruction::Unimplemented
                }
            }
            _ => ThumbInstruction::Unimplemented,
        }
    }

    pub fn execute(&self, bus: &mut Bus, cpu: &mut CPU) -> bool {
        let mut is_error = false;

        match self {
            Self::ProgramCounterRelativeLoad(program_counter_relative_load) => {
                program_counter_relative_load.execute(bus, cpu)
            }
            Self::MoveShiftedRegister(move_shifted_register) => {
                move_shifted_register.execute(cpu);
            }
            Self::ConditionalBranch(conditional_branch) => {
                conditional_branch.execute(cpu);
            }
            Self::Unimplemented => is_error = true,
        };

        is_error
    }
}

impl fmt::Debug for ThumbInstruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ProgramCounterRelativeLoad(program_counter_relative_load) => {
                write!(f, "{:#?}", program_counter_relative_load)
            }
            Self::MoveShiftedRegister(move_shifted_register) => {
                write!(f, "{:#?}", move_shifted_register)
            }
            Self::ConditionalBranch(conditional_branch) => {
                write!(f, "{:#?}", conditional_branch)
            }
            Self::Unimplemented => write!(f, "Unimplemented"),
        }
    }
}
