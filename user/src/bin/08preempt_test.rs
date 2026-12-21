#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

use user_lib::{
    fork,
    getpid,
    get_time,
    waitpid,
};

fn work(name: &str) {
    for i in 1..=5 {
        println!(
            "[{}] PID={}, step={}",
            name,
            getpid(),
            i,
        );

        let start = get_time();

        //忙等待，不主动调用yield
        while get_time() - start < 100 {
            core::hint::spin_loop();
        }
    }
}

#[unsafe(no_mangle)]
fn main() -> i32 {
    let pid = fork();

    if pid == 0 {
        work("Child");

        return 0;
    }

    work("Parent");

    let mut exit_code = 0;

    waitpid(
        pid as usize,
        &mut exit_code,
    );

    println!("preempt_test passed!");

    0
}