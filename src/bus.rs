use crate::cartridge::cartridge::Cartridge;

pub struct Bus {
    cartridge: Cartridge,
}

const GAME_PAK_ROM_START: u32 = 0x8000_0000;

impl Bus {
    pub fn initialize(cartridge_file_path: String) -> Bus {
        let cartridge: Cartridge = Cartridge::from_file_path(cartridge_file_path);

        Bus { cartridge }
    }

    pub fn read_u32(&self, address: u32) -> u32 {
        match address {
            GAME_PAK_ROM_START..0xA0000000 => self.cartridge.read_u32(address - GAME_PAK_ROM_START),
            _ => unimplemented!("Address not mapped"),
        }
    }
}
