pub fn sign_extend(value: u32, from_bit: u32) -> i32 {
    let left_shifted_value = (value << (32 - from_bit)) as i32;
    left_shifted_value >> (32 - from_bit)
}

pub fn bit(value: impl Into<u64>, bit: u32) -> bool {
    (value.into() & (1 << bit)) != 0
}

pub fn set_bit(value: &mut u32, bit: u32) {
    *value |= (1 << bit);
}

pub fn clear_bit(value: &mut u32, bit: u32) {
    *value &= !(1 << bit)
}
