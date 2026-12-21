#![no_std]
#![no_main]

mod io;
mod sync;
mod vga;

use core::panic::PanicInfo;

#[unsafe(no_mangle)]
pub extern "C" fn kernel_main() -> ! {
    vga::init();

    println!("42");
    println!("Welcome to KFS!");
    print!("KFS> ");

    loop {
        core::hint::spin_loop();
    }
}

#[panic_handler]
fn panic(info: &PanicInfo<'_>) -> ! {
    vga::print_panic(format_args!("\n[KERNEL PANIC]\n{info}\n"));

    loop {
        core::hint::spin_loop();
    }
}
