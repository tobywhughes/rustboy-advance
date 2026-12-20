pub const ON_BOARD_WORK_RAM_START: usize = 0x0200_0000;
pub const ON_BOARD_WORK_RAM_END: usize = 0x0204_0000;

pub const ON_CHIP_WORK_RAM_START: usize = 0x0300_0000;
pub const ON_CHIP_WORK_RAM_END: usize = 0x0300_8000;

pub struct WorkRAM {
    on_board_work_ram: [u8; ON_BOARD_WORK_RAM_END - ON_BOARD_WORK_RAM_START],
    on_chip_work_ram: [u8; ON_CHIP_WORK_RAM_END - ON_CHIP_WORK_RAM_START],
}

impl WorkRAM {
    pub fn new() -> Self {
        Self {
            on_board_work_ram: [0; ON_BOARD_WORK_RAM_END - ON_BOARD_WORK_RAM_START],
            on_chip_work_ram: [0; ON_CHIP_WORK_RAM_END - ON_CHIP_WORK_RAM_START],
        }
    }

    fn write_u32_to_board(&mut self, address: usize, value: u32) {
        let base_address = address - ON_BOARD_WORK_RAM_START;

        self.on_board_work_ram[base_address..(base_address + 4)]
            .copy_from_slice(&value.to_le_bytes());
    }

    fn write_u32_to_chip(&mut self, address: usize, value: u32) {
        let base_address = address - ON_CHIP_WORK_RAM_START;

        self.on_chip_work_ram[base_address..(base_address + 4)]
            .copy_from_slice(&value.to_le_bytes());
    }

    pub fn write_u32(&mut self, address: usize, value: u32) {
        match address {
            ON_BOARD_WORK_RAM_START..ON_BOARD_WORK_RAM_END => {
                self.write_u32_to_board(address, value)
            }
            ON_CHIP_WORK_RAM_START..ON_CHIP_WORK_RAM_END => {
                self.write_u32_to_chip(address, value);
            }
            _ => panic!("Invalid address written to WRAM"),
        };
    }

    fn read_u32_from_board(&self, address: usize) -> u32 {
        let base_address = address - ON_BOARD_WORK_RAM_START;

        u32::from_le_bytes(
            self.on_board_work_ram[base_address..(base_address + 4)]
                .try_into()
                .unwrap(),
        )
    }

    fn read_u32_from_chip(&self, address: usize) -> u32 {
        let base_address = address - ON_CHIP_WORK_RAM_START;

        u32::from_le_bytes(
            self.on_chip_work_ram[base_address..(base_address + 4)]
                .try_into()
                .unwrap(),
        )
    }

    pub fn read_u32(&self, address: usize) -> u32 {
        match address {
            ON_BOARD_WORK_RAM_START..ON_BOARD_WORK_RAM_END => self.read_u32_from_board(address),
            ON_CHIP_WORK_RAM_START..ON_CHIP_WORK_RAM_END => self.read_u32_from_chip(address),
            _ => panic!("Invalid address written to WRAM"),
        }
    }
}
