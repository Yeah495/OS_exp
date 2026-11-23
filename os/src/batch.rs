use core::arch::asm;
use core::cell::RefCell;
use lazy_static::*;

use crate::trap::TrapContext;

const MAX_APP_NUM: usize = 16;

const APP_BASE_ADDRESS: usize = 0x80400000;

const APP_SIZE_LIMIT: usize = 0x20000;

const USER_STACK_SIZE: usize = 4096 * 2;
const KERNEL_STACK_SIZE: usize = 4096 * 2;


//栈空间定义

#[repr(align(4096))]
struct KernelStack {
    data: [u8; KERNEL_STACK_SIZE],
}

#[repr(align(4096))]
struct UserStack {
    data: [u8; USER_STACK_SIZE],
}

static KERNEL_STACK: KernelStack = KernelStack {
    data: [0; KERNEL_STACK_SIZE],
};

static USER_STACK: UserStack = UserStack {
    data: [0; USER_STACK_SIZE],
};


impl KernelStack {
    fn get_sp(&self) -> usize {
        self.data.as_ptr() as usize + KERNEL_STACK_SIZE
    }

    pub fn push_context(
        &self,
        cx: TrapContext,
    ) -> &'static mut TrapContext {
        let cx_ptr = (
            self.get_sp() - core::mem::size_of::<TrapContext>()
        ) as *mut TrapContext;

        unsafe {
            *cx_ptr = cx;
            cx_ptr.as_mut().unwrap()
        }
    }
}

impl UserStack {
    fn get_sp(&self) -> usize {
        self.data.as_ptr() as usize + USER_STACK_SIZE
    }
}


//应用程序管理器

struct AppManager {
    inner: RefCell<AppManagerInner>,
}

struct AppManagerInner {
    num_app: usize,
    current_app: usize,
    app_start: [usize; MAX_APP_NUM + 1],
}

unsafe impl Sync for AppManager {}


impl AppManagerInner {
    //打印所有应用程序的信息
    pub fn print_app_info(&self) {
        println!("[kernel] num_app = {}", self.num_app);

        for i in 0..self.num_app {
            println!(
                "[kernel] app_{} [{:#x}, {:#x})",
                i,
                self.app_start[i],
                self.app_start[i + 1]
            );
        }
    }

    //将指定应用程序加载到内存
    unsafe fn load_app(&self, app_id: usize) {
        if app_id >= self.num_app {
            panic!("All applications completed!");
        }

        println!("[kernel] Loading app_{}", app_id);

        //清空指令缓存
        unsafe {
            asm!("fence.i");
        }

        //清空应用程序运行区域
        (APP_BASE_ADDRESS..APP_BASE_ADDRESS + APP_SIZE_LIMIT)
            .for_each(|addr| unsafe {
                (addr as *mut u8).write_volatile(0);
            });

        //获取应用程序源地址
        let app_src = unsafe {
            core::slice::from_raw_parts(
                self.app_start[app_id] as *const u8,
                self.app_start[app_id + 1] - self.app_start[app_id],
            )
        };

        //获取应用程序目标地址
        let app_dst = unsafe {
            core::slice::from_raw_parts_mut(
                APP_BASE_ADDRESS as *mut u8,
                app_src.len(),
            )
        };

        //将应用程序复制到指定地址
        app_dst.copy_from_slice(app_src);
    }

    //获取当前应用程序编号
    pub fn get_current_app(&self) -> usize {
        self.current_app
    }

    //切换到下一个应用程序
    pub fn move_to_next_app(&mut self) {
        self.current_app += 1;
    }
}


//全局应用程序管理器

lazy_static! {
    static ref APP_MANAGER: AppManager = AppManager {
        inner: RefCell::new({
            unsafe extern "C" {
                fn _num_app();
            }

            //获取应用程序数量
            let num_app_ptr =
                _num_app as *const () as *const usize;

            let num_app = unsafe {
                num_app_ptr.read_volatile()
            };

            //获取应用程序起始地址表
            let mut app_start: [usize; MAX_APP_NUM + 1] =
                [0; MAX_APP_NUM + 1];

            let app_start_raw: &[usize] = unsafe {
                core::slice::from_raw_parts(
                    num_app_ptr.add(1),
                    num_app + 1,
                )
            };

            app_start[..=num_app].copy_from_slice(app_start_raw);

            AppManagerInner {
                num_app,
                current_app: 0,
                app_start,
            }
        }),
    };
}


//对外接口

//初始化应用程序管理器
pub fn init() {
    print_app_info();
}

//打印应用程序信息
pub fn print_app_info() {
    APP_MANAGER.inner.borrow().print_app_info();
}

//执行下一个应用程序
pub fn run_next_app() -> ! {
    let current_app = APP_MANAGER
        .inner
        .borrow()
        .get_current_app();

    //加载当前应用程序
    unsafe {
        APP_MANAGER.inner.borrow().load_app(current_app);
    }

    //更新应用程序编号
    APP_MANAGER.inner.borrow_mut().move_to_next_app();

    //调用汇编函数，恢复Trap上下文并进入用户态
    unsafe extern "C" {
        fn __restore(cx_addr: usize);
    }

    unsafe {
        __restore(
            KERNEL_STACK.push_context(
                TrapContext::app_init_context(
                    APP_BASE_ADDRESS,
                    USER_STACK.get_sp(),
                ),
            ) as *const _ as usize,
        );
    }

    panic!("Unreachable in batch::run_current_app!");
}
