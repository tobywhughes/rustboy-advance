use std::fmt;

use crate::{
    bitwise::{bit, sign_extend},
    cpu::cpu::CPU,
    opcode::ThumbCode,
};

pub struct ThumbBranch {
    offset: u32,
}

impl ThumbBranch {
    pub fn from_thumbcode(thumbcode: ThumbCode) -> Self {
        Self {
            offset: (thumbcode.0 & 0x7FF) as u32,
        }
    }

    pub fn execute(&self, cpu: &mut CPU) {
        let offset_extended = sign_extend(self.offset << 1, 12);

        let branch_address = cpu
            .registers
            .get_register_by_index(15)
            .wrapping_add_signed(offset_extended);

        cpu.registers.set_program_counter(branch_address);
    }
}

impl fmt::Debug for ThumbBranch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Branch")
            .field("Offset", &format_args!("0x{:03X}", &self.offset))
            .finish()
    }
}
