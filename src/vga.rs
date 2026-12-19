mod buffer;
mod color;

pub use color::Color;

use buffer::{BUFFER_HEIGHT, BUFFER_WIDTH, Buffer};
use color::ColorCode;

use crate::sync::SpinLock;
use core::fmt::{self, Write};

static WRITER: SpinLock<Writer> = SpinLock::new(Writer::new());

pub(crate) fn clear_screen() {
    WRITER.lock().clear_screen();
}

pub(crate) fn print(args: fmt::Arguments<'_>) -> fmt::Result {
    WRITER.lock().write_fmt(args)
}

pub(crate) fn print_panic(args: fmt::Arguments<'_>) {
    let Some(mut writer) = WRITER.try_lock() else {
        return;
    };

    writer.set_color(Color::LightRed, Color::Black);

    let _ = writer.write_fmt(args);
}

struct Writer {
    row: usize,
    col: usize,
    color: ColorCode,
    buffer: Buffer,
}

impl Writer {
    const fn new() -> Self {
        Self {
            row: 0,
            col: 0,
            color: ColorCode::new(Color::White, Color::Black),
            buffer: Buffer::new(),
        }
    }

    fn write_byte(&mut self, byte: u8) {
        let byte = match byte {
            b'\n' => return self.new_line(),
            0x20..=0x7e => byte,
            _ => 0xfe,
        };

        if self.col >= BUFFER_WIDTH {
            self.new_line();
        }

        self.buffer.write_char(self.row, self.col, byte, self.color);
        self.col += 1;
    }

    fn write_string(&mut self, s: &str) {
        for byte in s.bytes() {
            self.write_byte(byte);
        }
    }

    fn clear_screen(&mut self) {
        self.buffer.clear_buffer(self.color);
        self.row = 0;
        self.col = 0;
    }

    fn set_color(&mut self, fg: Color, bg: Color) {
        self.color = ColorCode::new(fg, bg);
    }

    fn new_line(&mut self) {
        if self.row == BUFFER_HEIGHT - 1 {
            self.buffer.scroll_up(self.color);
        } else {
            self.row += 1;
        }
        self.col = 0;
    }
}

impl fmt::Write for Writer {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.write_string(s);
        Ok(())
    }
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)+) => {
        $crate::vga::print(core::format_args!($($arg)+)).unwrap()
    };
}

#[macro_export]
macro_rules! println {
    () => {
        $crate::print!("\n")
    };
    ($($arg:tt)+) => {
        $crate::print!("{}\n", core::format_args!($($arg)+))
    };
}
