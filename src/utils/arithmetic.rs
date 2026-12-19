use crate::{
    cpu::cpu::CPU,
    utils::condition::{
        determine_carry_flag_from_addition, determine_carry_flag_from_compare,
        determine_negative_flag, determine_overflow_flag_from_addition,
        determine_overflow_flag_from_compare, determine_zero_flag,
    },
};

pub fn subtract_set_flags(minuend: u32, subtrahend: u32, cpu: &mut CPU) -> u32 {
    let (result, _) = determine_carry_flag_from_compare(minuend, subtrahend, cpu);
    determine_overflow_flag_from_compare(minuend as i32, subtrahend as i32, cpu);
    determine_zero_flag(result, cpu);
    determine_negative_flag(result, cpu);

    result
}

pub fn add_set_flags(augend: u32, addend: u32, cpu: &mut CPU) -> u32 {
    let (result, _) = determine_carry_flag_from_addition(augend, addend, cpu);
    determine_overflow_flag_from_addition(augend as i32, addend as i32, cpu);
    determine_zero_flag(result, cpu);
    determine_negative_flag(result, cpu);

    result
}
