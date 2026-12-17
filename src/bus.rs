use crate::{
    cartridge::cartridge::Cartridge,
    interrupt::{INTERRUPT_MASTER_ENABLE_REGISTER, InterruptControl},
};

pub struct Bus {
    cartridge: Cartridge,
    interrupt_control: InterruptControl,
}

const GAME_PAK_ROM_START: u32 = 0x0800_0000;

impl Bus {
    pub fn initialize(cartridge_file_path: String) -> Bus {
        let cartridge: Cartridge = Cartridge::from_file_path(cartridge_file_path);

        Bus {
            cartridge,
            interrupt_control: InterruptControl::default(),
        }
    }

    pub fn read_u32(&self, address: u32) -> u32 {
        match address {
            GAME_PAK_ROM_START..0x0A000000 => self.cartridge.read_u32(address - GAME_PAK_ROM_START),
            _ => {
                println!("Attempted u32 read at unmapped address [0x{:08X}]", address);
                unimplemented!("Address not mapped")
            }
        }
    }

    pub fn write_u32(&mut self, address: u32, value: u32) {
        match address {
            INTERRUPT_MASTER_ENABLE_REGISTER => self.interrupt_control.set_master_enable(value),
            _ => {
                println!(
                    "Attempted write value 0x{:08X} unmapped address [0x{:08X}]",
                    value, address
                );
                unimplemented!("Address not mapped")
            }
        }
    }

    pub fn read_u8(&self, address: u32) -> u8 {
        match address {
            _ => unimplemented!("Address not mapped"),
        }
    }

    pub fn write_u8(&mut self, address: u32, value: u8) {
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

    pub fn read_u16(&self, address: u32) -> u16 {
        match address {
            GAME_PAK_ROM_START..0x0A000000 => self.cartridge.read_u16(address - GAME_PAK_ROM_START),
            _ => {
                println!("Attempted u16 read at unmapped address [0x{:08X}]", address);
                unimplemented!("Address not mapped")
            }
        }
    }
}
