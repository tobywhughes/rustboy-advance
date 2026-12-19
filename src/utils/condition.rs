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

pub fn determine_carry_flag_from_compare(
    minuend: u32,
    subtrahend: u32,
    cpu: &mut CPU,
) -> (u32, bool) {
    // Inverted borrow, so set_flag should be flipped
    let (value, set_flag) = minuend.overflowing_sub(subtrahend);

    cpu.registers
        .current_program_status_register
        .write_carry_flag(!set_flag);

    (value, !set_flag)
}

pub fn determine_overflow_flag_from_compare(
    minuend: i32,
    subtrahend: i32,
    cpu: &mut CPU,
) -> (i32, bool) {
    let (value, set_flag) = minuend.overflowing_sub(subtrahend);

    cpu.registers
        .current_program_status_register
        .write_overflow_flag(set_flag);

    (value, set_flag)
}

pub fn determine_carry_flag_from_addition(augend: u32, addend: u32, cpu: &mut CPU) -> (u32, bool) {
    let (value, set_flag) = augend.overflowing_add(addend);

    cpu.registers
        .current_program_status_register
        .write_carry_flag(set_flag);

    (value, set_flag)
}

pub fn determine_overflow_flag_from_addition(
    augend: i32,
    addend: i32,
    cpu: &mut CPU,
) -> (i32, bool) {
    let (value, set_flag) = augend.overflowing_add(addend);

    cpu.registers
        .current_program_status_register
        .write_overflow_flag(set_flag);

    (value, set_flag)
}
