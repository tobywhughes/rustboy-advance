use crate::bitwise::bit;

pub const DISPLAY_CONTROL_ADDRESS: usize = 0x0400_0000;

// Representing as u32, upper 16 bits are unused/unimplemented (gbatek docs as "green swap")
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct DisplayControl(pub u32);

pub struct GraphicsRegisters {
    display_control: DisplayControl,
}

impl GraphicsRegisters {
    pub fn new() -> Self {
        Self {
            display_control: DisplayControl(0),
        }
    }

    pub fn write_display_control(&mut self, value: u32) {
        if bit(value, 7) {
            unimplemented!("Forced Blank triggered");
        }

        self.display_control = DisplayControl(value & 0xFFFF);
    }
}
