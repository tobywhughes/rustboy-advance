use crate::graphics::{palette::Palette, registers::GraphicsRegisters, vram::VRAM};

// Currently duplicated
const WIDTH: usize = 240;
const HEIGHT: usize = 160;
const TOTAL_PIXELS: usize = 240 * 160;

pub struct Graphics {
    pub graphics_registers: GraphicsRegisters,
    pub vram: VRAM,
    pub palette: Palette,
}

impl Graphics {
    pub fn new() -> Self {
        Self {
            graphics_registers: GraphicsRegisters::new(),
            vram: VRAM::new(),
            palette: Palette::new(),
        }
    }

    pub fn get_framebuffer(&self) -> [u8; TOTAL_PIXELS * 4] {
        let mut frame_buffer = [0x00_u8; 240 * 160 * 4];

        for i in 0..TOTAL_PIXELS {
            frame_buffer[(i * 4) + 3] = 0xFF;
        }

        if self.graphics_registers.display_control.video_mode() == "BG03"
            && self
                .graphics_registers
                .display_control
                .is_display_enabled(2)
        {
            for i in 0..TOTAL_PIXELS {
                let pixel_value = self.vram.vram[i];

                let red = pixel_value & 0x1F;
                let green = (pixel_value >> 5) & 0x1F;
                let blue = (pixel_value >> 10) & 0x1F;

                frame_buffer[i * 4] = ((red << 3) | (red >> 2)) as u8;
                frame_buffer[(i * 4) + 1] = ((green << 3) | (green >> 2)) as u8;
                frame_buffer[(i * 4) + 2] = ((blue << 3) | (blue >> 2)) as u8;
            }
        }

        frame_buffer
    }
}
