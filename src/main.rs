use serde::Deserialize;
use std::fs;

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

    let raw_rom_data: Box<[u8]> = fs::read(config.rom.path)
        .expect("Failed to read ROM at provided path")
        .into_boxed_slice();

    println!(
        "FIRST BYTE TEST: 0x{:08X}",
        u32::from_le_bytes(raw_rom_data[0..4].try_into().unwrap())
    );

    rustboy_advance::run();
}
