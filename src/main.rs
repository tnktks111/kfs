#![no_std]
#![no_main]

mod vga;

use core::fmt::Write;
use core::panic::PanicInfo;

#[unsafe(no_mangle)]
pub extern "C" fn kernel_main() -> ! {
    let mut writer = vga::Writer::new();

    writer.clear_screen();

    writeln!(writer, "{}", 42).unwrap();
    write!(writer, "value = ").unwrap();
    writeln!(writer, "{}", 42).unwrap();
    writeln!(writer, "address = {:#x}", 0xb8000usize).unwrap();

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
