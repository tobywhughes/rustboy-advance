use std::panic::{AssertUnwindSafe, catch_unwind};

use eframe::egui::{self, Color32, ColorImage, RichText, Vec2, vec2};

use crate::system::System;

pub struct RustboyAdvanceApp {
    system: System,
    error_text: String,
}

const WIDTH: usize = 240;
const HEIGHT: usize = 160;
const TOTAL_PIXELS: usize = 240 * 160;
const LCD_SIZE: Vec2 = vec2(WIDTH as f32, HEIGHT as f32);

impl RustboyAdvanceApp {
    pub fn new(cc: &eframe::CreationContext<'_>, cartridge_file_path: String) -> Self {
        let system = System::boot(cartridge_file_path);

        Self {
            system,
            error_text: String::from(""),
        }
    }
}

impl eframe::App for RustboyAdvanceApp {
    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        if self.system.is_error {
            return;
        }

        let result = catch_unwind(AssertUnwindSafe(|| {
            for _ in 0..10_000 {
                if self.system.is_error {
                    break;
                }
                self.system.step();
            }
        }));

        if let Err(error) = result {
            self.system.is_error = true;
            if let Some(error_string) = error.downcast_ref::<&'static str>() {
                self.error_text = (*error_string).to_string();
            } else if let Some(error_string) = error.downcast_ref::<String>() {
                self.error_text = error_string.clone()
            } else {
                self.error_text = "Unknown panic payload".to_string()
            }
        }

        ctx.request_repaint();
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.columns(2, |columns| {
                columns[0].centered_and_justified(|lcd_ui| {
                    // 240 × 160 pixels
                    let mut temp_framebuffer = [0x00; WIDTH * HEIGHT * 4];

                    for i in 0..TOTAL_PIXELS {
                        temp_framebuffer[(i * 4) + 3] = 0xFF;
                    }

                    let temp_image =
                        ColorImage::from_rgba_unmultiplied([WIDTH, HEIGHT], &temp_framebuffer);

                    let texture =
                        lcd_ui
                            .ctx()
                            .load_texture("lcd", temp_image, egui::TextureOptions::NEAREST);

                    lcd_ui.image((texture.id(), LCD_SIZE * 2.0));
                });

                egui::ScrollArea::vertical()
                    .auto_shrink([false, true])
                    .show(&mut columns[1], |scroll_area| {
                        scroll_area.vertical(|debug_ui| {
                            if self.system.is_error {
                                debug_ui.label(
                                    RichText::new(format!("Error: {}", self.error_text))
                                        .monospace()
                                        .color(Color32::LIGHT_RED),
                                );
                            }
                            debug_ui.monospace(format!(
                                "PC: 0x{:08X}",
                                self.system.cpu.registers.program_counter()
                            ));
                            debug_ui
                                .monospace(format!("Opcode: {:#?}", self.system.current_opcode));
                            debug_ui
                                .monospace(format!("Registers: {:#?}", self.system.cpu.registers));
                            debug_ui.monospace(format!("{:#?}", self.system.bus.graphics_registers))
                        });
                    });
            });
        });
    }
}
