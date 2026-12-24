use std::fmt;

use crate::bitwise::bit;

pub const DISPLAY_CONTROL_ADDRESS: usize = 0x0400_0000;

#[derive(PartialEq)]
pub enum VideoMode {
    Mode0,
    Mode1,
    Mode2,
    Mode3,
    Mode4,
    Mode5,
    Prohibited,
}

impl VideoMode {
    pub fn from_display_control(display_control: DisplayControl) -> Self {
        match display_control.0 & 0x7 {
            0b000 => Self::Mode0,
            0b001 => Self::Mode1,
            0b010 => Self::Mode2,
            0b011 => Self::Mode3,
            0b100 => Self::Mode4,
            0b101 => Self::Mode5,
            _ => Self::Prohibited,
        }
    }
}

impl fmt::Debug for VideoMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let video_mode_string = match self {
            VideoMode::Mode0 => "Mode 0",
            VideoMode::Mode1 => "Mode 1",
            VideoMode::Mode2 => "Mode 2",
            VideoMode::Mode3 => "Mode 3",
            VideoMode::Mode4 => "Mode 4",
            VideoMode::Mode5 => "Mode 5",
            VideoMode::Prohibited => "Prohibited",
        };

        write!(f, "{}", video_mode_string)
    }
}

// Representing as u32, upper 16 bits are unused/unimplemented (gbatek docs as "green swap")
#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct DisplayControl(pub u32);

impl DisplayControl {
    // Will likely convert to enum
    pub fn video_mode(&self) -> VideoMode {
        VideoMode::from_display_control(*self)
    }

    fn is_cgb(&self) -> bool {
        bit(self.0, 3)
    }

    fn is_display_frame_1(&self) -> bool {
        bit(self.0, 4)
    }

    fn is_h_blank_interval_free(&self) -> bool {
        bit(self.0, 5)
    }

    fn is_obj_character_vram_mapping_1d(&self) -> bool {
        bit(self.0, 6)
    }

    fn is_forced_blank(&self) -> bool {
        bit(self.0, 7)
    }

    pub fn is_display_enabled(&self, index: u32) -> bool {
        bit(self.0, 8 + index)
    }
}

impl fmt::Debug for DisplayControl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DisplayControl")
            .field("Video Mode", &self.video_mode())
            .field("BG0 Enabled", &self.is_display_enabled(0))
            .field("BG1 Enabled", &self.is_display_enabled(1))
            .field("BG2 Enabled", &self.is_display_enabled(2))
            .field("BG3 Enabled", &self.is_display_enabled(3))
            .field("OBJ Enabled", &self.is_display_enabled(4))
            .field("Window 1 Enabled", &self.is_display_enabled(5))
            .field("Window 2 Enabled", &self.is_display_enabled(6))
            .field("ObJ Window Enabled", &self.is_display_enabled(7))
            .field("CGB Mode", &self.is_cgb())
            .field(
                "Display Frame",
                &(if self.is_display_frame_1() { 1 } else { 0 }),
            )
            .field("H-Blank Interval Free", &self.is_h_blank_interval_free())
            .field(
                "OBJ Character Mapping Dimensions",
                &(if self.is_obj_character_vram_mapping_1d() {
                    1
                } else {
                    2
                }),
            )
            .field("Forced Blank", &self.is_forced_blank())
            .finish()
    }
}

pub struct GraphicsRegisters {
    pub display_control: DisplayControl,
}

impl GraphicsRegisters {
    pub fn new() -> Self {
        Self {
            display_control: DisplayControl(0),
        }
    }

    pub fn write_display_control(&mut self, value: u32) {
        if bit(value, 5) {
            unimplemented!("Forced Blank triggered");
        }

        if bit(value, 7) {
            unimplemented!("Forced Blank triggered");
        }

        self.display_control = DisplayControl(value & 0xFFFF);
    }
}

impl fmt::Debug for GraphicsRegisters {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Graphics Registers")
            .field(&format_args!("{:#?}", &self.display_control))
            .finish()
    }
}
