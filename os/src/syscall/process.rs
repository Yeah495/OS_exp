use crate::task::{
    suspend_current_and_run_next,
    exit_current_and_run_next,
    current_task,
    current_user_token,
    add_task,
};

use crate::mm::{
    translated_str,
    translated_refmut,
};

use crate::loader::get_app_data_by_name;
use crate::timer::get_time_ms;
use alloc::sync::Arc;

pub fn sys_exit(exit_code: i32) -> ! {
    exit_current_and_run_next(exit_code);
}

pub fn sys_yield() -> isize {
    suspend_current_and_run_next();
    0
}

pub fn sys_get_time() -> isize {
    get_time_ms() as isize
}

pub fn sys_getpid() -> isize {
    current_task().unwrap().getpid() as isize
}

pub fn sys_fork() -> isize {
    let parent = current_task().unwrap();

    let new_task = parent.fork();

    let new_pid = new_task.getpid();

    let trap_cx = new_task
        .inner_exclusive_access()
        .get_trap_cx();

    //子进程的fork返回值为0
    trap_cx.x[10] = 0;

    //将子进程加入就绪队列
    add_task(new_task);

    //父进程返回子进程PID
    new_pid as isize
}

pub fn sys_exec(path: *const u8) -> isize {
    let token = current_user_token();

    let path = translated_str(token, path);

    if let Some(data) = get_app_data_by_name(path.as_str()) {
        let task = current_task().unwrap();

        task.exec(data);

        0
    } else {
        -1
    }
}

pub fn sys_waitpid(
    pid: isize,
    exit_code_ptr: *mut i32,
) -> isize {
    let task = current_task().unwrap();

    let mut inner = task.inner_exclusive_access();

    //查找是否存在符合条件的子进程
    if !inner.children.iter().any(|p| {
        pid == -1 || pid as usize == p.getpid()
    }) {
        return -1;
    }

    //查找已经退出的子进程
    let index = inner.children.iter().position(|p| {
        p.inner_exclusive_access().is_zombie()
            && (pid == -1 || pid as usize == p.getpid())
    });

    if let Some(idx) = index {
        let child = inner.children.remove(idx);

        assert_eq!(Arc::strong_count(&child), 1);

        let found_pid = child.getpid();

        let exit_code =
            child.inner_exclusive_access().exit_code;

        *translated_refmut(
            inner.memory_set.token(),
            exit_code_ptr,
        ) = exit_code;

        found_pid as isize
    } else {
        -2
    }
}