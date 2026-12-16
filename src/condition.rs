use std::fmt;

use crate::opcode::Opcode;

#[repr(transparent)]
pub struct ConditionCode(u8);

impl ConditionCode {
    // pub fn new(value: u8) -> ConditionCode {
    //     ConditionCode(value & 0x0F)
    // }

    pub fn from_opcode(opcode: Opcode) -> ConditionCode {
        ConditionCode(((opcode >> 28) & 0x0F) as u8)
    }

    fn get_mnemonic(&self) -> String {
        let mnemonic = match self.0 {
            0b0000 => "EQ",
            0b0001 => "NE",
            0b0010 => "CS",
            0b0011 => "CC",
            0b0100 => "MI",
            0b0101 => "PL",
            0b0110 => "VS",
            0b0111 => "VC",
            0b1000 => "HI",
            0b1001 => "LS",
            0b1010 => "GE",
            0b1011 => "LT",
            0b1100 => "GT",
            0b1101 => "LE",
            0b1110 => "AL",
            0b1111 => "NV",
            _ => unreachable!(),
        };

        String::from(mnemonic)
    }

    pub fn always(&self) -> bool {
        self.0 == 0b1110
    }
}

impl fmt::Debug for ConditionCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.get_mnemonic())
    }
}
