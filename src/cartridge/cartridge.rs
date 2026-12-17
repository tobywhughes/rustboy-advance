// Good Doc: https://problemkaputt.de/gbatek.htm#gbacartridgeheader

use std::fs;

use crate::cartridge::cartridge_header::CartridgeHeader;

#[allow(dead_code)]
pub struct Cartridge {
    raw_data: Box<[u8]>,
    pub header: CartridgeHeader,
}

impl Cartridge {
    pub fn from_file_path(file_path: String) -> Cartridge {
        let raw_data: Box<[u8]> = fs::read(file_path)
            .expect("Failed to read ROM at provided path")
            .into_boxed_slice();

        let header: CartridgeHeader =
            bytemuck::try_pod_read_unaligned(&raw_data[0..size_of::<CartridgeHeader>()])
                .expect("ROM too small.");

        Cartridge { raw_data, header }
    }

    pub fn read_u32(&self, address: u32) -> u32 {
        let address_low: usize = address as usize;
        let address_high: usize = address as usize + 4;

        if address_high <= self.raw_data.len() {
            let bytes: [u8; 4] = self.raw_data[address_low..address_high].try_into().unwrap();

            u32::from_le_bytes(bytes)
        } else {
            0
        }
    }

    pub fn read_u16(&self, address: u32) -> u16 {
        let address_low: usize = address as usize;
        let address_high: usize = address as usize + 2;

        if address_high <= self.raw_data.len() {
            let bytes: [u8; 2] = self.raw_data[address_low..address_high].try_into().unwrap();

            u16::from_le_bytes(bytes)
        } else {
            0
        }
    }
}
