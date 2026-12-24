use crate::graphics::{
    palette::Palette,
    registers::{GraphicsRegisters, VideoMode},
    vram::VRAM,
};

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

    fn is_active_mode_3(&self) -> bool {
        self.graphics_registers.display_control.video_mode() == VideoMode::Mode3
            && self
                .graphics_registers
                .display_control
                .is_display_enabled(2)
    }

    fn is_active_mode_4(&self) -> bool {
        self.graphics_registers.display_control.video_mode() == VideoMode::Mode4
            && self
                .graphics_registers
                .display_control
                .is_display_enabled(2)
    }

    fn write_5_bit_color_to_frame_buffer(
        &self,
        frame_buffer: &mut [u8],
        pixel_value: u16,
        frame_buffer_index: usize,
    ) {
        let red = pixel_value & 0x1F;
        let green = (pixel_value >> 5) & 0x1F;
        let blue = (pixel_value >> 10) & 0x1F;

        frame_buffer[frame_buffer_index * 4] = ((red << 3) | (red >> 2)) as u8;
        frame_buffer[(frame_buffer_index * 4) + 1] = ((green << 3) | (green >> 2)) as u8;
        frame_buffer[(frame_buffer_index * 4) + 2] = ((blue << 3) | (blue >> 2)) as u8;
    }

    fn build_mode_3_frame_buffer(&self, frame_buffer: &mut [u8]) {
        for i in 0..TOTAL_PIXELS {
            let pixel_value = self.vram.vram[i];

            self.write_5_bit_color_to_frame_buffer(frame_buffer, pixel_value, i);
        }
    }

    fn build_mode_4_frame_buffer(&self, frame_buffer: &mut [u8]) {
        for i in 0..TOTAL_PIXELS {
            let pixel_palette_halfword = self.vram.vram[i / 2];

            let pixel_palette_index = if i % 2 == 0 {
                pixel_palette_halfword as u8
            } else {
                (pixel_palette_halfword >> 8) as u8
            };

            let pixel_value = self.palette.bg_palette_ram[pixel_palette_index as usize];

            self.write_5_bit_color_to_frame_buffer(frame_buffer, pixel_value, i);
        }
    }

    pub fn get_framebuffer(&self) -> [u8; TOTAL_PIXELS * 4] {
        let mut frame_buffer = [0x00_u8; 240 * 160 * 4];

        for i in 0..TOTAL_PIXELS {
            frame_buffer[(i * 4) + 3] = 0xFF;
        }

        if self.is_active_mode_3() {
            self.build_mode_3_frame_buffer(&mut frame_buffer);
        } else if self.is_active_mode_4() {
            self.build_mode_4_frame_buffer(&mut frame_buffer);
        }

        frame_buffer
    }
}
