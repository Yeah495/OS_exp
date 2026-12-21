#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

use user_lib::{
    fork,
    getpid,
    sleep,
};

#[unsafe(no_mangle)]
fn main() -> i32 {
    let pid = fork();

    if pid == 0 {
        println!(
            "[orphan_test] Child PID = {}",
            getpid(),
        );

        sleep(500);

        println!("[orphan_test] Child exiting");

        return 23;
    }

    println!(
        "[orphan_test] Parent PID = {}",
        getpid(),
    );

    println!(
        "[orphan_test] Child PID = {}",
        pid,
    );

    println!("[orphan_test] Parent exiting first");

    0
}