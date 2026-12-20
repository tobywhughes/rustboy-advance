use crate::{
    cartridge::cartridge::Cartridge,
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
}

const GAME_PAK_ROM_START: usize = 0x0800_0000;

impl Bus {
    pub fn initialize(cartridge_file_path: String) -> Bus {
        let cartridge: Cartridge = Cartridge::from_file_path(cartridge_file_path);

        Bus {
            cartridge,
            interrupt_control: InterruptControl::default(),
            work_ram: WorkRAM::new(),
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
                println!(
                    "Attempted u32 read at unmapped address [0x{:08X}]",
                    aligned_address
                );
                unimplemented!("Address not mapped")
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
            _ => {
                println!(
                    "Attempted write value 0x{:08X} unmapped address [0x{:08X}]",
                    value, aligned_address
                );
                unimplemented!("Address not mapped")
            }
        }
    }

    pub fn read_u8(&self, address: usize) -> u8 {
        match address {
            _ => unimplemented!("Address not mapped"),
        }
    }

    pub fn write_u8(&mut self, address: usize, value: u8) {
        match address {
            _ => {
                println!(
                    "Attempted write value 0x{:02X} unmapped address [0x{:08X}]",
                    value, address
                );
                unimplemented!("Address not mapped")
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
                println!(
                    "Attempted u16 read at unmapped address [0x{:08X}]",
                    aligned_address
                );
                unimplemented!("Address not mapped")
            }
        }
    }
}
