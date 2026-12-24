use super::buffer::{BUFFER_HEIGHT, BUFFER_WIDTH, ScreenChar};
use super::color::{Color, ColorCode};
use core::fmt;

pub(super) struct Screen {
    pub(super) cells: [[ScreenChar; BUFFER_WIDTH]; BUFFER_HEIGHT],
    pub(super) row: usize,
    pub(super) col: usize,
    color: ColorCode,
}

impl Screen {
    pub(super) const fn new() -> Self {
        let color = ColorCode::new(Color::White, Color::Black);

        let blank = ScreenChar {
            ascii_char: b' ',
            color_code: color,
        };

        Self {
            cells: [[blank; BUFFER_WIDTH]; BUFFER_HEIGHT],
            row: 0,
            col: 0,
            color,
        }
    }

    fn blank(&self) -> ScreenChar {
        ScreenChar {
            ascii_char: b' ',
            color_code: self.color,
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

        self.cells[self.row][self.col] = ScreenChar {
            ascii_char: byte,
            color_code: self.color,
        };

        self.col += 1;
    }

    fn new_line(&mut self) {
        if self.row == BUFFER_HEIGHT - 1 {
            self.scroll_up();
        } else {
            self.row += 1;
        }

        self.col = 0;
    }

    fn scroll_up(&mut self) {
        self.cells.copy_within(1.., 0);

        self.cells[BUFFER_HEIGHT - 1] = [self.blank(); BUFFER_WIDTH];
    }

    pub(super) fn clear_screen(&mut self) {
        let blank = self.blank();

        self.cells.fill([blank; BUFFER_WIDTH]);

        self.row = 0;
        self.col = 0;
    }

    pub(super) fn set_color(&mut self, fg: Color, bg: Color) {
        self.color = ColorCode::new(fg, bg);
    }

    pub(super) fn backspace(&mut self) {
        if self.col == 0 {
            return;
        }

        self.col -= 1;

        self.cells[self.row][self.col] = self.blank();

        if self.col == 0 && self.row > 0 {
            self.row -= 1;
            self.col = BUFFER_WIDTH;
        }
    }
}

impl fmt::Write for Screen {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for byte in s.bytes() {
            self.write_byte(byte);
        }

        Ok(())
    }
}
