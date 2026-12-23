#![no_std]
#![no_main]

mod io;
mod keyboard;
mod sync;
mod vga;

use core::panic::PanicInfo;
use keyboard::{Input, KeyCode, Keyboard};

const PROMPT: &str = "KFS> ";

#[unsafe(no_mangle)]
pub extern "C" fn kernel_main() -> ! {
    vga::init();

    println!("42");
    println!("Welcome to KFS!");
    print!("{PROMPT}");

    let mut keyboard = Keyboard::new();
    let mut input_len: usize = 0;

    loop {
        let Some(byte) = keyboard::read_scancode() else {
            core::hint::spin_loop();
            continue;
        };

        let Some(input) = keyboard.feed(byte) else {
            continue;
        };

        match input {
            Input::Char(ch) => {
                print!("{ch}");
                input_len = input_len.saturating_add(1);
            }

            Input::Key(KeyCode::Enter | KeyCode::NumpadEnter) => {
                print!("\n{PROMPT}");
                input_len = 0;
            }

            Input::Key(KeyCode::Backspace) if input_len > 0 => {
                vga::backspace();
                input_len -= 1;
            }

            _ => {}
        }
    }
}

#[panic_handler]
fn panic(info: &PanicInfo<'_>) -> ! {
    vga::print_panic(format_args!("\n[KERNEL PANIC]\n{info}\n"));

    loop {
        core::hint::spin_loop();
    }
}
