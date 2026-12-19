#![no_std]
#![no_main]

mod sync;
mod vga;

use core::panic::PanicInfo;

fn print_second_digit() {
    println!("{}", 2);
}

#[unsafe(no_mangle)]
pub extern "C" fn kernel_main() -> ! {
    vga::clear_screen();

    print!("{}", 4);
    print_second_digit();

    println!();

    let address = 0xb8000usize;
    println!("address = {address:#x}");

    loop {
        core::hint::spin_loop();
    }
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
