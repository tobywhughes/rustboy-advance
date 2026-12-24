pub const BG_PALETTE_RAM_START: usize = 0x0500_0000;
pub const BG_PALETTE_RAM_END: usize = 0x0500_0200;
pub const BG_PALETTE_RAM_SIZE: usize = (BG_PALETTE_RAM_END - BG_PALETTE_RAM_START) / 2;

pub const OBJ_PALETTE_RAM_START: usize = 0x0500_0200;
pub const OBJ_PALETTE_RAM_END: usize = 0x0500_0400;
pub const OBJ_PALETTE_RAM_SIZE: usize = (OBJ_PALETTE_RAM_END - OBJ_PALETTE_RAM_START) / 2;

pub struct Palette {
    pub bg_palette_ram: [u16; BG_PALETTE_RAM_SIZE],
    pub obj_palette_ram: [u16; OBJ_PALETTE_RAM_SIZE],
}

impl Palette {
    pub fn new() -> Self {
        Self {
            bg_palette_ram: [0; BG_PALETTE_RAM_SIZE],
            obj_palette_ram: [0; OBJ_PALETTE_RAM_SIZE],
        }
    }

    fn write_u16_bg(&mut self, address: usize, value: u16) {
        let bg_palette_ram_offset = ((address - BG_PALETTE_RAM_START) & !0x1) / 2;

        self.bg_palette_ram[bg_palette_ram_offset] = value;
    }

    fn write_u16_obj(&mut self, address: usize, value: u16) {
        let obj_palette_ram_offset = ((address - OBJ_PALETTE_RAM_START) & !0x1) / 2;

        self.obj_palette_ram[obj_palette_ram_offset] = value;
    }

    pub fn write_u16(&mut self, address: usize, value: u16) {
        match address {
            BG_PALETTE_RAM_START..BG_PALETTE_RAM_END => self.write_u16_bg(address, value),
            OBJ_PALETTE_RAM_START..OBJ_PALETTE_RAM_END => self.write_u16_obj(address, value),
            _ => unreachable!(),
        }
    }

    fn write_u32_bg(&mut self, address: usize, value: u32) {
        let bg_palette_ram_offset = ((address - BG_PALETTE_RAM_START) & !0x3) / 2;

        self.bg_palette_ram[bg_palette_ram_offset] = value as u16;
        self.bg_palette_ram[bg_palette_ram_offset + 1] = (value >> 16) as u16;
    }

    fn write_u32_obj(&mut self, address: usize, value: u32) {
        let obj_palette_ram_offset = ((address - OBJ_PALETTE_RAM_START) & !0x3) / 2;

        self.obj_palette_ram[obj_palette_ram_offset] = value as u16;
        self.obj_palette_ram[obj_palette_ram_offset + 1] = (value >> 16) as u16;
    }

    pub fn write_u32(&mut self, address: usize, value: u32) {
        match address {
            BG_PALETTE_RAM_START..BG_PALETTE_RAM_END => self.write_u32_bg(address, value),
            OBJ_PALETTE_RAM_START..OBJ_PALETTE_RAM_END => self.write_u32_obj(address, value),
            _ => unreachable!(),
        }
    }
}
