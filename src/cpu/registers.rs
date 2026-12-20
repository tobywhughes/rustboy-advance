use std::fmt;

use crate::bitwise::{bit, clear_bit, set_bit};

const PC: usize = 15;

const NEGATIVE_FLAG: u32 = 31;
const ZERO_FLAG: u32 = 30;
const CARRY_FLAG: u32 = 29;
const OVERFLOW_FLAG: u32 = 28;

const FLAG_MASK: u32 = 0xF000_0000;
const CONTROL_MASK: u32 = 0x0000_00FF;
const T_MASK: u32 = 0x0000_0020;

#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct CurrentProgramStatusRegister(pub u32);

impl CurrentProgramStatusRegister {
    pub fn set_thumb_mode(&mut self) {
        set_bit(&mut self.0, 5)
    }

    pub fn clear_thumb_mode(&mut self) {
        clear_bit(&mut self.0, 5);
    }

    pub fn write_thumnb_state(&mut self, set_flag: bool) {
        if set_flag {
            self.set_thumb_mode()
        } else {
            self.clear_thumb_mode();
        }
    }

    pub fn is_thumb_mode(&self) -> bool {
        bit(self.0, 5)
    }

    pub fn write_negative_flag(&mut self, set_flag: bool) {
        if set_flag {
            set_bit(&mut self.0, NEGATIVE_FLAG);
        } else {
            clear_bit(&mut self.0, NEGATIVE_FLAG);
        }
    }

    pub fn write_zero_flag(&mut self, set_flag: bool) {
        if set_flag {
            set_bit(&mut self.0, ZERO_FLAG);
        } else {
            clear_bit(&mut self.0, ZERO_FLAG);
        }
    }

    pub fn write_carry_flag(&mut self, set_flag: bool) {
        if set_flag {
            set_bit(&mut self.0, CARRY_FLAG);
        } else {
            clear_bit(&mut self.0, CARRY_FLAG);
        }
    }

    pub fn write_overflow_flag(&mut self, set_flag: bool) {
        if set_flag {
            set_bit(&mut self.0, OVERFLOW_FLAG);
        } else {
            clear_bit(&mut self.0, OVERFLOW_FLAG);
        }
    }

    pub fn is_negative(&self) -> bool {
        bit(self.0, NEGATIVE_FLAG)
    }

    pub fn is_zero(&self) -> bool {
        bit(self.0, ZERO_FLAG)
    }

    pub fn is_carry(&self) -> bool {
        bit(self.0, CARRY_FLAG)
    }

    pub fn is_overflow(&self) -> bool {
        bit(self.0, OVERFLOW_FLAG)
    }
}

#[derive(PartialEq)]
enum CPUMode {
    User = 0x10,
    FIQ = 0x11,
    IRQ = 0x12,
    Supervisor = 0x13,
    Abort = 0x17,
    Undefined = 0x1B,
    System = 0x1F,
    Panic,
}

impl From<u32> for CPUMode {
    fn from(value: u32) -> Self {
        match value {
            0x10 => CPUMode::User,
            0x11 => CPUMode::FIQ,
            0x12 => CPUMode::IRQ,
            0x13 => CPUMode::Supervisor,
            0x17 => CPUMode::Abort,
            0x1B => CPUMode::Undefined,
            0x1F => CPUMode::System,
            _ => CPUMode::Panic,
        }
    }
}

pub struct Registers {
    registers: [u32; 16], // Active Registers
    pub current_program_status_register: CurrentProgramStatusRegister,
    cpu_mode: CPUMode,

    // Banking
    user_bank: [u32; 2],
    fiq_bank: [u32; 7],
    irq_bank: [u32; 2],
    supervisor_bank: [u32; 2],
    abort_bank: [u32; 2],
    undefined_bank: [u32; 2],
    non_fiq_bank: [u32; 5],
}

impl Registers {
    pub fn new(pc: u32) -> Self {
        let mut registers = [0; 16];
        registers[PC] = pc;
        Self {
            registers,
            current_program_status_register: CurrentProgramStatusRegister(0x1F),
            cpu_mode: CPUMode::System,
            user_bank: [0; 2],
            fiq_bank: [0; 7],
            irq_bank: [0; 2],
            supervisor_bank: [0; 2],
            abort_bank: [0; 2],
            undefined_bank: [0; 2],
            non_fiq_bank: [0; 5],
        }
    }

    pub fn program_counter(&self) -> u32 {
        self.registers[PC]
    }

    pub fn set_program_counter(&mut self, value: u32) {
        let masked_value = if self.current_program_status_register.is_thumb_mode() {
            value & !0x1
        } else {
            value & !0x3
        };

        self.registers[PC] = masked_value;
    }

    pub fn increment_program_counter(&mut self) {
        self.registers[PC] += if self.current_program_status_register.is_thumb_mode() {
            2
        } else {
            4
        };
    }

    pub fn set_register_by_index(&mut self, index: usize, value: u32) {
        self.registers[index] = value;
    }

    pub fn get_register_by_index(&mut self, index: usize) -> u32 {
        if index == PC {
            if self.current_program_status_register.is_thumb_mode() {
                self.registers[index] + 4
            } else {
                self.registers[index] + 8
            }
        } else {
            self.registers[index]
        }
    }

    pub fn set_cpsr(&mut self, mut value: u32, is_flags_preserve: bool, is_control_preserve: bool) {
        if is_flags_preserve {
            value = (self.current_program_status_register.0 & FLAG_MASK) | (value & !FLAG_MASK)
        }

        if is_control_preserve {
            value =
                (self.current_program_status_register.0 & CONTROL_MASK) | (value & !CONTROL_MASK)
        }

        debug_assert_eq!(
            bit(self.current_program_status_register.0, 5),
            bit(value, 5),
            "T bit updated?"
        );

        // Preserve T value always
        value = (self.current_program_status_register.0 & T_MASK) | (value & !T_MASK);

        // Get rid of reserved bits
        value &= FLAG_MASK | CONTROL_MASK;

        let cpu_mode = CPUMode::from(value & 0x1F);

        if cpu_mode == CPUMode::Panic {
            panic!("Invalid mode switch")
        } else {
            if cpu_mode != self.cpu_mode {
                self.set_cpu_mode(cpu_mode)
            }
        }

        self.current_program_status_register = CurrentProgramStatusRegister(value);
    }

    fn set_cpu_mode(&mut self, cpu_mode: CPUMode) {
        match self.cpu_mode {
            CPUMode::User | CPUMode::System => {
                self.user_bank.copy_from_slice(&self.registers[13..=14]);
            }
            CPUMode::FIQ => {
                self.fiq_bank.copy_from_slice(&self.registers[8..=14]);
                self.registers[8..=12].copy_from_slice(&self.non_fiq_bank);
            }
            CPUMode::IRQ => self.irq_bank.copy_from_slice(&self.registers[13..=14]),
            CPUMode::Supervisor => self
                .supervisor_bank
                .copy_from_slice(&self.registers[13..=14]),
            CPUMode::Abort => self.abort_bank.copy_from_slice(&self.registers[13..=14]),
            CPUMode::Undefined => self
                .undefined_bank
                .copy_from_slice(&self.registers[13..=14]),
            CPUMode::Panic => unreachable!("Invalid current CPU mode"),
        }

        match cpu_mode {
            CPUMode::User | CPUMode::System => {
                self.registers[13..=14].copy_from_slice(&self.user_bank);
            }
            CPUMode::FIQ => {
                self.non_fiq_bank.copy_from_slice(&self.registers[8..=12]);
                self.registers[8..=14].copy_from_slice(&self.fiq_bank);
            }
            CPUMode::IRQ => self.registers[13..=14].copy_from_slice(&self.irq_bank),
            CPUMode::Supervisor => self.registers[13..=14].copy_from_slice(&self.supervisor_bank),
            CPUMode::Abort => self.registers[13..=14].copy_from_slice(&self.abort_bank),
            CPUMode::Undefined => self.registers[13..=14].copy_from_slice(&self.undefined_bank),
            CPUMode::Panic => unreachable!("Invalid target CPU mode"),
        }

        self.cpu_mode = cpu_mode;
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

// Current Program Status Register (CPSR)
//   Bit   Expl.
//   31    N - Sign Flag       (0=Not Signed, 1=Signed)               ;\
//   30    Z - Zero Flag       (0=Not Zero, 1=Zero)                   ; Condition
//   29    C - Carry Flag      (0=Borrow/No Carry, 1=Carry/No Borrow) ; Code Flags
//   28    V - Overflow Flag   (0=No Overflow, 1=Overflow)            ;/
//   27    Q - Sticky Overflow (1=Sticky Overflow, ARMv5TE and up only)
//   26-25 Reserved            (For future use) - Do not change manually!
//   24    J - Jazelle Mode    (1=Jazelle Bytecode instructions) (if supported)
//   23-10 Reserved            (For future use) - Do not change manually!
//   9     E - Endian          (... Big endian)                  (ARM11 ?)
//   8     A - Abort disable   (1=Disable Imprecise Data Aborts) (ARM11 only)
//   7     I - IRQ disable     (0=Enable, 1=Disable)                     ;\
//   6     F - FIQ disable     (0=Enable, 1=Disable)                     ; Control
//   5     T - State Bit       (0=ARM, 1=THUMB) - Do not change manually!; Bits
//   4-0   M4-M0 - Mode Bits   (See below)                               ;/
