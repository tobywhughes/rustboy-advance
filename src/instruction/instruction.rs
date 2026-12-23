use std::fmt::{self};

use eframe::wgpu::naga::MathFunction::Sign;

use crate::{
    bitwise::bit,
    bus::Bus,
    condition::ConditionCode,
    cpu::cpu::CPU,
    instruction::{
        branch::Branch,
        branch_exchange::{self, BranchAndExchange},
        data_processing::DataProcessing,
        program_status_register_transfer::{self, ProgramStatusRegisterTransfer},
        single_data_transfer::SingleDataTransfer,
        thumb::{
            add_offset_to_stack_pointer::{self, AddOffsetToStackPointer},
            addition_subtraction::{self, AdditionSubtraction},
            alu_operation::{self, ALUOperation},
            branch_link::{self, BranchLink},
            conditional_branch::{self, ConditionalBranch},
            halfword_transfer::{self, HalfwordTransfer},
            hi_register_operation::{self, HiRegisterOperation},
            immediate_offset_transfer::{self, ImmediateOffsetTransfer},
            immediate_operation::{self, ImmediateOperation},
            move_shifted_register::{self, MoveShiftedRegister},
            multiple_data_transfer::{self, MultipleDataTransfer},
            program_counter_relative_load::{self, ProgramCounterRelativeLoad},
            push_pop_registers::{self, PushPopRegisters},
            sign_extended_transfer::{self, SignExtendedTransfer},
            stack_pointer_relative_transfer::{self, StackPointerRelativeTransfer},
            thumb_branch::ThumbBranch,
        },
    },
    opcode::{Opcode, ThumbCode},
};

pub struct Instruction {
    condition: ConditionCode,
    operation: Operation,
}

pub enum Operation {
    Branch(Branch),
    DataProcessing(DataProcessing),
    SingleDataTransfer(SingleDataTransfer),
    ProgramStatusRegisterTransfer(ProgramStatusRegisterTransfer),
    BranchAndExchange(BranchAndExchange),
    Unimplemented,
}

impl Operation {
    pub fn from_opcode(opcode: Opcode) -> Self {
        let opcode_triple: u32 = (opcode >> 25) & 0x7;

        match opcode_triple {
            0b101 => Self::Branch(Branch::from_opcode(opcode)),
            0b001 => Self::DataProcessing(DataProcessing::from_opcode(opcode)),
            0b010 => Self::SingleDataTransfer(SingleDataTransfer::from_opcode(opcode)),
            0b000 => {
                let processing_opcode = (opcode >> 21) & 0xF;
                let is_special_encoding =
                    !bit(opcode, 20) && (0b1000..=0b1011).contains(&processing_opcode);

                if (is_special_encoding) {
                    let is_psr = !bit(opcode, 4);
                    if is_psr {
                        Self::ProgramStatusRegisterTransfer(
                            ProgramStatusRegisterTransfer::from_opcode(opcode),
                        )
                    } else {
                        let is_bx = !bit(opcode, 7);
                        if is_bx {
                            Self::BranchAndExchange(BranchAndExchange::from_opcode(opcode))
                        } else {
                            Self::Unimplemented
                        }
                    }
                } else {
                    Self::DataProcessing(DataProcessing::from_opcode(opcode))
                }
            }
            _ => {
                println!("Unimplemented Triple: 0b{:03b}", opcode_triple);
                Self::Unimplemented
            }
        }
    }
}

impl Instruction {
    pub fn from_opcode(opcode: Opcode) -> Self {
        Self {
            condition: ConditionCode::from_opcode(opcode),
            operation: Operation::from_opcode(opcode),
        }
    }

    pub fn execute(&self, bus: &mut Bus, cpu: &mut CPU) -> bool {
        let mut is_error = false;

        if !self.condition.evaluate(cpu) {
            cpu.registers.increment_program_counter();
            return false;
        }

        match &self.operation {
            Operation::Branch(branch) => branch.execute(cpu),
            Operation::DataProcessing(data_processing) => data_processing.execute(cpu),
            Operation::SingleDataTransfer(single_data_transfer) => {
                single_data_transfer.execute(bus, cpu)
            }
            Operation::ProgramStatusRegisterTransfer(program_status_register_transfer) => {
                program_status_register_transfer.execute(cpu)
            }
            Operation::BranchAndExchange(branch_exchange) => branch_exchange.execute(cpu),
            Operation::Unimplemented => is_error = true,
        };

        is_error
    }
}

impl fmt::Debug for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.operation {
            Operation::Branch(branch) => write!(f, "{:#?}", branch),
            Operation::DataProcessing(branch) => write!(f, "{:#?}", branch),
            Operation::SingleDataTransfer(single_data_transfer) => {
                write!(f, "{:#?}", single_data_transfer)
            }
            Operation::ProgramStatusRegisterTransfer(program_status_register_transfer) => {
                write!(f, "{:#?}", program_status_register_transfer)
            }
            Operation::BranchAndExchange(branch_exchange) => write!(f, "{:#?}", branch_exchange),
            Operation::Unimplemented => write!(f, "Unimplemented"),
        }
    }
}

pub enum ThumbInstruction {
    ProgramCounterRelativeLoad(ProgramCounterRelativeLoad),
    MoveShiftedRegister(MoveShiftedRegister),
    ConditionalBranch(ConditionalBranch),
    ImmediateOperation(ImmediateOperation),
    BranchLink(BranchLink),
    AdditionSubtraction(AdditionSubtraction),
    HiRegisterOperation(HiRegisterOperation),
    ALUOperation(ALUOperation),
    MultipleDataTransfer(MultipleDataTransfer),
    ImmediateOffsetTransfer(ImmediateOffsetTransfer),
    PushPopRegisters(PushPopRegisters),
    HalfwordTransfer(HalfwordTransfer),
    Branch(ThumbBranch),
    AddOffsetToStackPointer(AddOffsetToStackPointer),
    StackPointerRelativeTransfer(StackPointerRelativeTransfer),
    SignExtendedTransfer(SignExtendedTransfer),
    Unimplemented,
}

// 010 1 00 1 110000101

impl ThumbInstruction {
    pub fn from_thumbcode(thumbcode: ThumbCode) -> Self {
        let thumbcode_triple: u16 = (thumbcode >> 13) & 0x7;

        match thumbcode_triple {
            0b000 => {
                let is_addition_subtraction = ((thumbcode >> 11) & 0x3) == 0b11;

                if is_addition_subtraction {
                    ThumbInstruction::AdditionSubtraction(AdditionSubtraction::from_thumbcode(
                        thumbcode,
                    ))
                } else {
                    ThumbInstruction::MoveShiftedRegister(MoveShiftedRegister::from_thumbcode(
                        thumbcode,
                    ))
                }
            }
            0b001 => {
                ThumbInstruction::ImmediateOperation(ImmediateOperation::from_thumbcode(thumbcode))
            }
            0b010 => {
                let thumbcode_double = (thumbcode >> 11) & 0x3;

                match thumbcode_double {
                    0b00 => {
                        if bit(thumbcode, 10) {
                            ThumbInstruction::HiRegisterOperation(
                                HiRegisterOperation::from_thumbcode(thumbcode),
                            )
                        } else {
                            ThumbInstruction::ALUOperation(ALUOperation::from_thumbcode(thumbcode))
                        }
                    }
                    0b01 => ThumbInstruction::ProgramCounterRelativeLoad(
                        ProgramCounterRelativeLoad::from_thumbcode(thumbcode),
                    ),
                    0b10 | 0b11 => {
                        let is_sign_extended_transfer = bit(thumbcode, 9);

                        if is_sign_extended_transfer {
                            ThumbInstruction::SignExtendedTransfer(
                                SignExtendedTransfer::from_thumbcode(thumbcode),
                            )
                        } else {
                            ThumbInstruction::Unimplemented
                        }
                    }
                    _ => unreachable!(),
                }
            }
            0b011 => ThumbInstruction::ImmediateOffsetTransfer(
                ImmediateOffsetTransfer::from_thumbcode(thumbcode),
            ),
            0b100 => {
                let is_sp_relative_load_store = bit(thumbcode, 12);

                if is_sp_relative_load_store {
                    ThumbInstruction::StackPointerRelativeTransfer(
                        StackPointerRelativeTransfer::from_thumbcode(thumbcode),
                    )
                } else {
                    ThumbInstruction::HalfwordTransfer(HalfwordTransfer::from_thumbcode(thumbcode))
                }
            }
            0b101 => {
                let is_load_address = !bit(thumbcode, 12);

                if is_load_address {
                    ThumbInstruction::Unimplemented
                } else {
                    let is_push_pop_registers = bit(thumbcode, 10);

                    if is_push_pop_registers {
                        ThumbInstruction::PushPopRegisters(PushPopRegisters::from_thumbcode(
                            thumbcode,
                        ))
                    } else {
                        ThumbInstruction::AddOffsetToStackPointer(
                            AddOffsetToStackPointer::from_thumbcode(thumbcode),
                        )
                    }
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
                    ThumbInstruction::MultipleDataTransfer(MultipleDataTransfer::from_thumbcode(
                        thumbcode,
                    ))
                }
            }
            0b111 => {
                let is_branch_link = bit(thumbcode, 12);

                if is_branch_link {
                    ThumbInstruction::BranchLink(BranchLink::from_thumbcode(thumbcode))
                } else {
                    ThumbInstruction::Branch(ThumbBranch::from_thumbcode(thumbcode))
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
            Self::ImmediateOperation(immediate_operation) => {
                immediate_operation.execute(cpu);
            }
            Self::BranchLink(branch_link) => {
                branch_link.execute(cpu);
            }
            Self::AdditionSubtraction(addition_subtraction) => {
                addition_subtraction.execute(cpu);
            }
            Self::HiRegisterOperation(hi_register_operation) => {
                hi_register_operation.execute(cpu);
            }
            Self::ALUOperation(alu_operation) => {
                alu_operation.execute(cpu);
            }
            Self::MultipleDataTransfer(multiple_data_transfer) => {
                multiple_data_transfer.execute(bus, cpu);
            }
            Self::ImmediateOffsetTransfer(immediate_offset_transfer) => {
                immediate_offset_transfer.execute(bus, cpu);
            }
            Self::PushPopRegisters(push_pop_registers) => {
                push_pop_registers.execute(bus, cpu);
            }
            Self::HalfwordTransfer(halfword_transfer) => {
                halfword_transfer.execute(bus, cpu);
            }
            Self::Branch(branch) => {
                branch.execute(cpu);
            }
            Self::AddOffsetToStackPointer(add_offset_to_stack_pointer) => {
                add_offset_to_stack_pointer.execute(cpu);
            }
            Self::StackPointerRelativeTransfer(stack_pointer_relative_transfer) => {
                stack_pointer_relative_transfer.execute(bus, cpu);
            }
            Self::SignExtendedTransfer(sign_extended_transfer) => {
                sign_extended_transfer.execute(bus, cpu);
            }
            Self::Unimplemented => unimplemented!("Unimplemented Opcode"),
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
            Self::ImmediateOperation(immediate_operation) => {
                write!(f, "{:#?}", immediate_operation)
            }
            Self::BranchLink(branch_link) => {
                write!(f, "{:#?}", branch_link)
            }
            Self::AdditionSubtraction(addition_subtraction) => {
                write!(f, "{:#?}", addition_subtraction)
            }
            Self::HiRegisterOperation(hi_register_operation) => {
                write!(f, "{:#?}", hi_register_operation)
            }
            Self::ALUOperation(alu_operation) => {
                write!(f, "{:#?}", alu_operation)
            }
            Self::MultipleDataTransfer(multiple_data_transfer) => {
                write!(f, "{:#?}", multiple_data_transfer)
            }
            Self::ImmediateOffsetTransfer(immediate_offset_transfer) => {
                write!(f, "{:#?}", immediate_offset_transfer)
            }
            Self::PushPopRegisters(push_pop_registers) => {
                write!(f, "{:#?}", push_pop_registers)
            }
            Self::HalfwordTransfer(halfword_transfer) => {
                write!(f, "{:#?}", halfword_transfer)
            }
            Self::Branch(branch) => {
                write!(f, "{:#?}", branch)
            }
            Self::AddOffsetToStackPointer(add_offset_to_stack_pointer) => {
                write!(f, "{:#?}", add_offset_to_stack_pointer)
            }
            Self::StackPointerRelativeTransfer(stack_pointer_relative_transfer) => {
                write!(f, "{:#?}", stack_pointer_relative_transfer)
            }
            Self::SignExtendedTransfer(sign_extended_transfer) => {
                write!(f, "{:#?}", sign_extended_transfer)
            }
            Self::Unimplemented => write!(f, "Unimplemented"),
        }
    }
}
