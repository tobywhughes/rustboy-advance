// Not really handling this yet, just getting the controls defined

pub const INTERRUPT_ENABLE_INTERRUPT_REQUEST: usize = 0x0400_0200;
pub const INTERRUPT_MASTER_ENABLE_REGISTER: usize = 0x0400_0208;

#[derive(Default)]
pub struct InterruptControl {
    master_enable: bool,
}

impl InterruptControl {
    pub fn set_master_enable(&mut self, value: u32) {
        self.master_enable = value > 0
    }
}
