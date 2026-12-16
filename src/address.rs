use std::fmt;

use crate::{bitwise::sign_extend, opcode::Opcode};

#[repr(transparent)]
pub struct Offset(i32);

impl Offset {
    // Determine if all opcodes follow this offset logic
    pub fn from_opcode(opcode: Opcode) -> Offset {
        let sign_extended_value = sign_extend(opcode.into(), 24);
        Offset(sign_extended_value << 2)
    }

    pub fn as_i32(&self) -> i32 {
        self.0
    }
}

impl fmt::Debug for Offset {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "0x{:08X}", self.0)
    }
}
