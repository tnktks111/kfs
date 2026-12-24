#![no_std]
#![no_main]

mod io;
mod keyboard;
mod sync;
mod vga;

use core::panic::PanicInfo;
use keyboard::{Input, KeyCode, Keyboard};

const PROMPT: &str = "KFS> ";
const MAX_INPUT_LEN: usize = vga::SCREEN_CELLS - PROMPT.len();

fn screen_shortcut(input: Input, alt: bool) -> Option<usize> {
    if !alt {
        return None;
    }

    match input {
        Input::Key(KeyCode::F1) => Some(0),
        Input::Key(KeyCode::F2) => Some(1),
        Input::Key(KeyCode::F3) => Some(2),
        Input::Key(KeyCode::F4) => Some(3),
        _ => None,
    }
}

fn active_input(lengths: &mut [Option<usize>; vga::SCREEN_COUNT]) -> &mut usize {
    let index = vga::active_index();

    lengths[index].get_or_insert_with(|| {
        print!("{PROMPT}");
        0
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn kernel_main() -> ! {
    vga::init();

    println!("42");
    println!("Welcome to KFS!");

    let mut keyboard = Keyboard::new();

    let mut lengths = [None; vga::SCREEN_COUNT];
    let mut input_len = active_input(&mut lengths);

    loop {
        let Some(byte) = keyboard::read_scancode() else {
            core::hint::spin_loop();
            continue;
        };

        let Some(input) = keyboard.feed(byte) else {
            continue;
        };

        if let Some(index) = screen_shortcut(input, keyboard.alt_pressed()) {
            vga::switch_to(index);

            input_len = active_input(&mut lengths);

            continue;
        }

        match input {
            Input::Char(ch) if *input_len < MAX_INPUT_LEN => {
                print!("{ch}");
                *input_len = (*input_len).saturating_add(1);
            }

            Input::Key(KeyCode::Enter | KeyCode::NumpadEnter) => {
                print!("\n{PROMPT}");
                *input_len = 0;
            }

            Input::Key(KeyCode::Backspace) if *input_len > 0 => {
                vga::backspace();
                *input_len -= 1;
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
