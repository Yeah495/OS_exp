#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

use core::ptr::{
    addr_of_mut,
    read_volatile,
    write_volatile,
};

#[repr(align(4096))]
struct PageBuffer([u8; 8192]);

static mut BUFFER: PageBuffer =
    PageBuffer([0; 8192]);

#[unsafe(no_mangle)]
fn main() -> i32 {
    let p = addr_of_mut!(BUFFER).cast::<u8>();

    unsafe {
        assert_eq!(read_volatile(p), 0);
        assert_eq!(read_volatile(p.add(4095)), 0);
        assert_eq!(read_volatile(p.add(4096)), 0);
        assert_eq!(read_volatile(p.add(8191)), 0);

        let msg = b"CROSS-PAGE OK";

        for (i, &b) in msg.iter().enumerate() {
            write_volatile(p.add(4092 + i), b);
        }

        for (i, &b) in msg.iter().enumerate() {
            assert_eq!(
                read_volatile(p.add(4092 + i)),
                b
            );
        }

        let bytes = core::slice::from_raw_parts(
            p.add(4092),
            msg.len(),
        );

        println!(
            "{}",
            core::str::from_utf8(bytes).unwrap()
        );
    }

    println!("BSS zero and cross-page access OK!");

    println!("Test memory OK!");

    0
}