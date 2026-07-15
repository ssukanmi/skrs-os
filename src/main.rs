#![no_std]
#![no_main]
#![feature(ascii_char, ascii_char_variants)]

pub mod vga;

use core::panic::PanicInfo;

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    println!("Hello");
    println!("Wörld!");
    // println!("World!");
    loop {}
}

#[panic_handler]
pub fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    loop {}
}
