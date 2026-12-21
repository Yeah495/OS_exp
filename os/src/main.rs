#![no_std]
#![no_main]
#![feature(alloc_error_handler)]

use core::arch::global_asm;

extern crate alloc;

#[macro_use]
extern crate bitflags;

#[macro_use]
mod console;

mod lang_items;
mod sbi;
mod syscall;
mod trap;
mod loader;
mod config;
mod task;
mod timer;
mod sync;
mod mm;

global_asm!(include_str!("entry.asm"));
global_asm!(include_str!("link_app.S"));

fn clear_bss() {
    unsafe extern "C" {
        fn sbss();
        fn ebss();
    }

    unsafe {
        core::slice::from_raw_parts_mut(
            sbss as *const () as usize as *mut u8,
            ebss as *const () as usize
                - sbss as *const () as usize,
        ).fill(0);
    }
}

#[unsafe(no_mangle)]
pub fn rust_main() -> ! {
    clear_bss();

    println!("[kernel] Hello, world!");

    //初始化内存管理
    mm::init();

    println!("[kernel] back to world!");

    //检查内核地址空间
    mm::remap_test();

    //创建初始进程
    task::add_initproc();

    println!("[kernel] initproc created!");

    //初始化Trap处理
    trap::init();

    //开启时钟中断
    trap::enable_timer_interrupt();

    //设置下一次时钟中断
    timer::set_next_trigger();

    //显示所有应用程序
    loader::list_apps();

    //进入处理器调度循环
    task::run_tasks();

    panic!("Unreachable in rust_main!");
}