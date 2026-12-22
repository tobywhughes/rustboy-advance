use eframe::egui;
use serde::Deserialize;
use std::fs;

use crate::{app::app::RustboyAdvanceApp, system::System};

mod address;
mod app;
mod bitwise;
mod bus;
mod cartridge;
mod condition;
mod cpu;
mod graphics;
mod instruction;
mod interrupt;
mod opcode;
mod system;
mod utils;
mod work_ram;

#[derive(Deserialize)]
struct Config {
    rom: RomConfig,
}

#[derive(Deserialize)]
struct RomConfig {
    path: String,
}

const CONFIG_PATH: &'static str = "config.toml";

fn parse_config() -> Config {
    let config_file_exists = fs::exists(CONFIG_PATH).unwrap();

    if config_file_exists {
        let config_raw_string = fs::read_to_string(CONFIG_PATH).unwrap();
        let config: Config = toml::from_str(&config_raw_string).expect("Failed to parse TOML");

        return config;
    } else {
        todo!("Implement ways to configure besides the config file")
    }
}

fn main() {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1100.0, 400.0]),
        ..Default::default()
    };

    let config = parse_config();

    eframe::run_native(
        "Rustboy Advance",
        native_options,
        Box::new(|cc| Ok(Box::new(RustboyAdvanceApp::new(cc, config.rom.path)))),
    )
    .unwrap();
}
