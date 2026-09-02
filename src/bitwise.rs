pub fn sign_extend(value: u32, from_bit: u32) -> i32 {
    let left_shifted_value = (value << (32 - from_bit)) as i32;
    left_shifted_value >> (32 - from_bit)
}
