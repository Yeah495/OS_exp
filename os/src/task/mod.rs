mod context;
mod switch;
mod task;
mod pid;
mod manager;
mod processor;

use alloc::sync::Arc;
use lazy_static::*;

use crate::loader::get_app_data_by_name;

pub use context::TaskContext;

pub use task::{
    TaskControlBlock,
    TaskStatus,
};

pub use pid::{
    PidHandle,
    pid_alloc,
    KernelStack,
};

pub use manager::add_task;

use manager::fetch_task;
use switch::__switch;

pub use processor::{
    run_tasks,
    current_task,
    current_user_token,
    current_trap_cx,
};

use processor::{
    take_current_task,
    schedule,
};

lazy_static! {
    pub static ref INITPROC: Arc<TaskControlBlock> =
        Arc::new(
            TaskControlBlock::new(
                get_app_data_by_name("initproc")
                    .unwrap(),
            ),
        );
}

//将初始进程加入就绪队列
pub fn add_initproc() {
    add_task(INITPROC.clone());
}

//暂停当前进程并进行调度
pub fn suspend_current_and_run_next() {
    let task = take_current_task().unwrap();

    let mut task_inner =
        task.inner_exclusive_access();

    let task_cx_ptr =
        &mut task_inner.task_cx as *mut TaskContext;

    task_inner.task_status = TaskStatus::Ready;

    drop(task_inner);

    //将当前进程重新加入就绪队列
    add_task(task);

    schedule(task_cx_ptr);
}

//退出当前进程并进行调度
pub fn exit_current_and_run_next(
    exit_code: i32,
) -> ! {
    let task = take_current_task().unwrap();

    if task.getpid() == 0 {
        panic!("initproc should not exit!");
    }

    let mut inner =
        task.inner_exclusive_access();

    //将进程标记为僵尸状态
    inner.task_status = TaskStatus::Zombie;

    //保存进程退出码
    inner.exit_code = exit_code;

    //将孤儿进程交给initproc管理
    {
        let mut initproc_inner =
            INITPROC.inner_exclusive_access();

        for child in inner.children.iter() {
            child.inner_exclusive_access().parent =
                Some(Arc::downgrade(&*INITPROC));

            initproc_inner.children.push(
                child.clone(),
            );
        }
    }

    inner.children.clear();

    //回收用户地址空间的数据页
    inner.memory_set.recycle_data_pages();

    drop(inner);
    drop(task);

    //已退出的进程不需要保存原上下文
    let mut unused = TaskContext::zero_init();

    schedule(&mut unused as *mut _);

    panic!("Unreachable in exit_current_and_run_next!");
}