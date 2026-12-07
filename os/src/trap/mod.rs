use core::arch::global_asm;

global_asm!(include_str!("trap.S"));

mod context;

use riscv::register::{
    scause::{
        self,
        Exception,
        Trap,
        Interrupt,
    },
    stval,
    stvec,
    sie,
};

use crate::syscall::syscall;

use crate::timer::set_next_trigger;

use crate::task::{
    suspend_current_and_run_next,
};

//时钟中断
pub fn enable_timer_interrupt() {
    unsafe {
        sie::set_stimer();
    }
}

//初始化Trap入口
pub fn init() {
    unsafe extern "C" {
        fn __alltraps();
    }

    unsafe {
        stvec::write(
            __alltraps as *const () as usize,
            stvec::TrapMode::Direct,
        );
    }
}


//Trap分发与处理
#[unsafe(no_mangle)]
pub fn trap_handler(
    cx: &mut TrapContext,
) -> &mut TrapContext {

    let scause = scause::read();
    let stval = stval::read();

    match scause.cause() {
        Trap::Exception(Exception::UserEnvCall) => {

            cx.sepc += 4;

            cx.x[10] = syscall(
                cx.x[17],
                [
                    cx.x[10],
                    cx.x[11],
                    cx.x[12],
                ],
            ) as usize;
        }

        //时钟中断
        Trap::Interrupt(Interrupt::SupervisorTimer) => {
            set_next_trigger();
            suspend_current_and_run_next();
        }

        Trap::Exception(Exception::StoreFault)
        |
        Trap::Exception(Exception::StorePageFault) => {

            println!(
                "[kernel] PageFault in application, core dumped."
            );

            //run_next_app();
        }

        //非法指令
        Trap::Exception(Exception::IllegalInstruction) => {

            println!(
                "[kernel] IllegalInstruction in application, core dumped."
            );

            //run_next_app();
        }

        _ => {

            panic!(
                "Unsupported trap {:?}, stval = {:#x}!",
                scause.cause(),
                stval
            );
        }
    }

    cx
}

pub use context::TrapContext;
