#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

use user_lib::{getpid, exec};

#[unsafe(no_mangle)]
fn main() -> i32 {
    println!(
        "[exec_test] Current PID = {}",
        getpid(),
    );

    println!("[exec_test] Executing 05fork_test");

    let result = exec("05fork_test\0");

    println!("[exec_test] exec failed: {}", result);

    -1
}