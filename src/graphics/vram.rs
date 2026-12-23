use crate::address;

pub const VRAM_START: usize = 0x0600_0000;
pub const VRAM_END: usize = 0x0601_8000;

pub const VRAM_SIZE: usize = (VRAM_END - VRAM_START) / 2;

pub struct VRAM {
    pub vram: [u16; VRAM_SIZE],
}

impl VRAM {
    pub fn new() -> Self {
        Self {
            vram: [0; VRAM_SIZE],
        }
    }

    pub fn write_u16(&mut self, address: usize, value: u16) {
        let vram_offset = ((address - VRAM_START) & !0x1) / 2;

        self.vram[vram_offset] = value;
    }

    pub fn write_u32(&mut self, address: usize, value: u32) {
        let vram_offset = ((address - VRAM_START) & !0x3) / 2;

        self.vram[vram_offset] = value as u16;
        self.vram[vram_offset + 1] = (value >> 16) as u16;
    }
}
