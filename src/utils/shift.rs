use crate::{
    cpu::cpu::CPU,
    utils::condition::{
        determine_carry_flag_from_preshift_bit, determine_negative_flag, determine_zero_flag,
    },
};

pub fn logical_shift_left(value: u32, shift_value: u32, cpu: &mut CPU) -> u32 {
    let result_value: u32;

    if shift_value != 0 {
        determine_carry_flag_from_preshift_bit(value, 32 - shift_value, cpu);
        result_value = value << shift_value;
    } else {
        result_value = value
    }

    determine_zero_flag(result_value, cpu);
    determine_negative_flag(result_value, cpu);

    result_value
}

pub fn logical_shift_right(value: u32, shift_value: u32, cpu: &mut CPU) -> u32 {
    let result_value: u32;

    if shift_value != 0 {
        determine_carry_flag_from_preshift_bit(value, shift_value - 1, cpu);
        result_value = value >> shift_value;
    } else {
        determine_carry_flag_from_preshift_bit(value, 31, cpu);
        result_value = 0
    }

    determine_zero_flag(result_value, cpu);
    determine_negative_flag(result_value, cpu);

    result_value
}

pub fn arithmetic_shift_right(value: u32, shift_value: u32, cpu: &mut CPU) -> u32 {
    let result_value: u32;

    if shift_value != 0 {
        determine_carry_flag_from_preshift_bit(value, shift_value - 1, cpu);

        result_value = ((value as i32) >> shift_value) as u32;
    } else {
        let is_carry = determine_carry_flag_from_preshift_bit(value, 31, cpu);
        result_value = if is_carry { !0 } else { 0 }
    }

    determine_zero_flag(result_value, cpu);
    determine_negative_flag(result_value, cpu);

    result_value
}
