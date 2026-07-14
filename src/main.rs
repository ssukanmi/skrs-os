#![no_std]
#![no_main]

// use core::arch::asm;
use core::panic::PanicInfo;

static HELLO: &[u8] = b"Hello World!";

#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    // let msg = b"Hello, World!";
    // for &ch in msg {
    //     unsafe {
    //         asm!(
    //             "mov ah, 0x0E",   // INT 10h function to print a char
    //             "mov al, {0}",    // The input ASCII char
    //             "int 0x10",       // Call the BIOS Interrupt Function
    //             // --- settings ---
    //             in(reg_byte) ch,  // {0} Will become the register with the char
    //             out("ax") _,      // Lock the 'ax' as output reg, so it won't be used elsewhere
    //         );
    //     }
    // }

    // unsafe {
    //     asm!("hlt"); // Halt the system
    // };

    let vga_buffer = 0xb8000 as *mut u8;

    for (i, &byte) in HELLO.iter().enumerate() {
        unsafe {
            *vga_buffer.offset(i as isize * 2) = byte;
            *vga_buffer.offset(i as isize * 2 + 1) = 0xb;
        }
    }

    loop {}
}

#[panic_handler]
pub fn panic(_info: &PanicInfo) -> ! {
    loop {}
}
