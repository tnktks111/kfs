mod buffer;
mod color;

pub use color::Color;

use buffer::{BUFFER_HEIGHT, BUFFER_WIDTH, Buffer};
use color::ColorCode;
use core::fmt;

pub struct Writer {
    row: usize,
    col: usize,
    color: ColorCode,
    buffer: Buffer,
}

impl Writer {
    pub fn new() -> Self {
        Self {
            row: 0,
            col: 0,
            color: ColorCode::new(Color::White, Color::Black),
            buffer: Buffer::new(),
        }
    }

    pub fn write_byte(&mut self, byte: u8) {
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

    pub fn write_string(&mut self, s: &str) {
        for byte in s.bytes() {
            self.write_byte(byte);
        }
    }

    pub fn clear_screen(&mut self) {
        self.buffer.clear_buffer(self.color);
        self.row = 0;
        self.col = 0;
    }

    pub fn set_color(&mut self, fg: Color, bg: Color) {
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
