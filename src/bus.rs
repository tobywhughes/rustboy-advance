use crate::{
    address,
    cartridge::cartridge::Cartridge,
    graphics::{
        graphics::Graphics,
        palette::{
            BG_PALETTE_RAM_END, BG_PALETTE_RAM_START, OBJ_PALETTE_RAM_END, OBJ_PALETTE_RAM_START,
        },
        registers::{DISPLAY_CONTROL_ADDRESS, GraphicsRegisters},
        vram::{VRAM, VRAM_END, VRAM_START},
    },
    interrupt::{INTERRUPT_MASTER_ENABLE_REGISTER, InterruptControl},
    work_ram::{
        ON_BOARD_WORK_RAM_END, ON_BOARD_WORK_RAM_START, ON_CHIP_WORK_RAM_END,
        ON_CHIP_WORK_RAM_START, WorkRAM,
    },
};

pub struct Bus {
    cartridge: Cartridge,
    interrupt_control: InterruptControl,
    work_ram: WorkRAM,
    pub graphics: Graphics,
}

const GAME_PAK_ROM_START: usize = 0x0800_0000;

impl Bus {
    pub fn initialize(cartridge_file_path: String) -> Bus {
        let cartridge: Cartridge = Cartridge::from_file_path(cartridge_file_path);

        Bus {
            cartridge,
            interrupt_control: InterruptControl::default(),
            work_ram: WorkRAM::new(),
            graphics: Graphics::new(),
        }
    }

    pub fn read_u32(&self, address: usize) -> u32 {
        let rotation = ((address & 0x3) * 8) as u32; // Misaligned reads are rotated
        let aligned_address = address & !0x3;

        let value = match address {
            ON_BOARD_WORK_RAM_START..ON_BOARD_WORK_RAM_END
            | ON_CHIP_WORK_RAM_START..ON_CHIP_WORK_RAM_END => {
                self.work_ram.read_u32(aligned_address)
            }
            GAME_PAK_ROM_START..0x0A000000 => self
                .cartridge
                .read_u32(aligned_address - GAME_PAK_ROM_START),
            _ => {
                unimplemented!(
                    "Attempted u32 read at unmapped address [0x{:08X}]",
                    aligned_address
                )
            }
        };

        value.rotate_right(rotation)
    }

    pub fn write_u32(&mut self, address: usize, value: u32) {
        let aligned_address = address & !0x3;

        match address {
            INTERRUPT_MASTER_ENABLE_REGISTER => self.interrupt_control.set_master_enable(value),
            ON_BOARD_WORK_RAM_START..ON_BOARD_WORK_RAM_END
            | ON_CHIP_WORK_RAM_START..ON_CHIP_WORK_RAM_END => {
                self.work_ram.write_u32(aligned_address, value)
            }
            DISPLAY_CONTROL_ADDRESS => self
                .graphics
                .graphics_registers
                .write_display_control(value),
            VRAM_START..VRAM_END => self.graphics.vram.write_u32(address, value),
            BG_PALETTE_RAM_START..BG_PALETTE_RAM_END
            | OBJ_PALETTE_RAM_START..OBJ_PALETTE_RAM_END => {
                self.graphics.palette.write_u32(address, value)
            }
            _ => {
                unimplemented!(
                    "Attempted write u32 value 0x{:08X} unmapped address [0x{:08X}]",
                    value,
                    aligned_address
                )
            }
        }
    }

    pub fn read_u8(&self, address: usize) -> u8 {
        match address {
            _ => unimplemented!("Attempted u8 read at unmapped address [0x{:08X}]", address),
        }
    }

    pub fn write_u8(&mut self, address: usize, value: u8) {
        match address {
            _ => {
                unimplemented!(
                    "Attempted write u8 value 0x{:02X} unmapped address [0x{:08X}]",
                    value,
                    address
                )
            }
        }
    }

    pub fn read_u16(&self, address: usize) -> u16 {
        let aligned_address = address & !0x1;

        match address {
            GAME_PAK_ROM_START..0x0A000000 => self
                .cartridge
                .read_u16(aligned_address - GAME_PAK_ROM_START),
            _ => {
                unimplemented!(
                    "Attempted u16 read at unmapped address [0x{:08X}]",
                    aligned_address
                )
            }
        }
    }

    pub fn write_u16(&mut self, address: usize, value: u16) {
        let address: usize = address & !0x1;

        match address {
            VRAM_START..VRAM_END => self.graphics.vram.write_u16(address, value),
            BG_PALETTE_RAM_START..BG_PALETTE_RAM_END
            | OBJ_PALETTE_RAM_START..OBJ_PALETTE_RAM_END => {
                self.graphics.palette.write_u16(address, value)
            }
            _ => {
                unimplemented!(
                    "Attempted u16 value 0x{:04X} at unmapped address [0x{:08X}]",
                    value,
                    address
                )
            }
        }
    }
}
