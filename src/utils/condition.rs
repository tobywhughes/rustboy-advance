use crate::{bitwise::bit, cpu::cpu::CPU};

pub fn determine_negative_flag(value: u32, cpu: &mut CPU) -> bool {
    let set_flag = bit(value, 31);

    cpu.registers
        .current_program_status_register
        .write_negative_flag(set_flag);

    set_flag
}

pub fn determine_zero_flag(value: u32, cpu: &mut CPU) -> bool {
    let set_flag = value == 0;

    cpu.registers
        .current_program_status_register
        .write_zero_flag(set_flag);

    set_flag
}

pub fn determine_carry_flag_from_preshift_bit(
    value: u32,
    preshift_bit: u32,
    cpu: &mut CPU,
) -> bool {
    let set_flag = bit(value, preshift_bit);

    cpu.registers
        .current_program_status_register
        .write_carry_flag(set_flag);

    set_flag
}
