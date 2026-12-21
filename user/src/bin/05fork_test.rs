#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

use core::sync::atomic::{
    AtomicUsize,
    Ordering,
};

use user_lib::{
    fork,
    getpid,
    waitpid,
};

static DATA: AtomicUsize = AtomicUsize::new(7);

#[unsafe(no_mangle)]
fn main() -> i32 {
    let parent_pid = getpid();

    println!(
        "[fork_test] Parent PID = {}",
        parent_pid,
    );

    let pid = fork();

    if pid == 0 {
        println!(
            "[fork_test] Child PID = {}",
            getpid(),
        );

        DATA.store(99, Ordering::SeqCst);

        println!(
            "[fork_test] Child DATA = {}",
            DATA.load(Ordering::SeqCst),
        );

        return 37;
    }

    let mut exit_code = 0;

    let child_pid = waitpid(
        pid as usize,
        &mut exit_code,
    );

    println!(
        "[fork_test] Recycled child PID = {}",
        child_pid,
    );

    println!(
        "[fork_test] Child exit code = {}",
        exit_code,
    );

    println!(
        "[fork_test] Parent DATA = {}",
        DATA.load(Ordering::SeqCst),
    );

    assert_eq!(child_pid, pid);
    assert_eq!(exit_code, 37);

    assert_eq!(
        DATA.load(Ordering::SeqCst),
        7,
    );

    println!("fork_test passed!");

    0
}