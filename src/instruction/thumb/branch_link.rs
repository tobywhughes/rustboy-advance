use std::fmt;

use crate::{
    bitwise::{bit, sign_extend},
    cpu::cpu::CPU,
    opcode::ThumbCode,
};

pub struct BranchLink {
    is_low_offset: bool,
    offset: u32,
}

impl BranchLink {
    pub fn from_thumbcode(thumbcode: ThumbCode) -> Self {
        Self {
            is_low_offset: bit(thumbcode.0, 11),
            offset: (thumbcode.0 & 0x7FF) as u32,
        }
    }

    pub fn execute(&self, cpu: &mut CPU) {
        if !self.is_low_offset {
            let extended_offset = sign_extend(self.offset, 11) << 12;
            let branch_address = cpu
                .registers
                .get_register_by_index(15)
                .wrapping_add_signed(extended_offset);

            cpu.registers.set_register_by_index(14, branch_address);
            cpu.registers.increment_program_counter();
        } else {
            let link_address = cpu.registers.program_counter().wrapping_add(2) | 0b1;

            let low_offset = self.offset << 1;
            let branch_address = cpu
                .registers
                .get_register_by_index(14)
                .wrapping_add(low_offset);

            cpu.registers.set_program_counter(branch_address);
            cpu.registers.set_register_by_index(14, link_address);
        }
    }
}

impl fmt::Debug for BranchLink {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Long Branch With Link")
            .field("Is Low Offset", &self.is_low_offset)
            .field("Offset", &format_args!("0x{:03X}", &self.offset))
            .finish()
    }
}
