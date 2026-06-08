use crate::config::CLOCK_FREQ;
use riscv::register::time;
use crate::sbi::set_timer;

pub fn get_time() -> usize {
    time::read()
}

pub fn get_time_ms() -> usize {
    get_time() / (CLOCK_FREQ / 1000)
}

pub fn set_next_trigger() {
    set_timer(get_time() + CLOCK_FREQ);
}