use serde::Deserialize;
use std::fs;

use crate::{bus::Bus, cpu::cpu::CPU, opcode::Opcode};

mod address;
mod bitwise;
mod bus;
mod cartridge;
mod condition;
mod cpu;
mod instruction;
mod opcode;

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
    let config = parse_config();

    println!("ROM PATH: {}", config.rom.path);

    let cpu: CPU = CPU::default();
    let bus: Bus = Bus::initialize(config.rom.path);

    let entry_opcode = Opcode(bus.read_u32(cpu.registers.program_counter()));

    println!("{:#?}", entry_opcode);

    rustboy_advance::run();
}
