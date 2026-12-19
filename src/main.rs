#![no_std]
#![no_main]

mod sync;
mod vga;

use core::panic::PanicInfo;

fn print_second_digit() {
    vga::print(format_args!("{}\n", 2)).unwrap();
}

#[unsafe(no_mangle)]
pub extern "C" fn kernel_main() -> ! {
    vga::clear_screen();

    vga::print(format_args!("{}", 4)).unwrap();
    print_second_digit();

    vga::print(format_args!("address = {:#x}\n", 0xb8000usize)).unwrap();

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
