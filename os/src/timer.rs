use riscv::register::time;
use crate::sbi::set_timer;
use crate::config::CLOCK_FREQ;

const TICKS_PER_SEC: usize = 1000;
const MSEC_PER_SEC: usize = 1000;

//获取当前时钟计数器的值
pub fn get_time() -> usize {
    time::read()
}

//设置下一次时钟中断
pub fn set_next_trigger() {
    set_timer(get_time() + CLOCK_FREQ / TICKS_PER_SEC);
}

//获取当前时间（毫秒）
pub fn get_time_ms() -> usize {
    time::read() / (CLOCK_FREQ / MSEC_PER_SEC)
}