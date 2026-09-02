// Good Doc: https://problemkaputt.de/gbatek.htm#gbacartridgeheader

use bytemuck::{Pod, Zeroable};
use std::fmt;

#[derive(Pod, Zeroable, Copy, Clone)]
#[repr(C)]
pub struct CartridgeHeader {
    pub entry_opcode: [u8; 4],
    logo: [u8; 156],
    title: [u8; 12],
    game_code: u32,
    maker_code: u16,
    x96: u8, //Must be 0x96
    unit_code: u8,
    device_type: u8,
    reserved_1: [u8; 7],
    version: u8,
    complement_check: u8,
    reserved_2: u16,
}

impl fmt::Display for CartridgeHeader {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(
            f,
            "Entry Opcode: 0x{:08X}",
            u32::from_le_bytes(self.entry_opcode)
        )?;
        write!(f, "Title: {}", String::from_utf8_lossy(&self.title))
    }
}
