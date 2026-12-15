use super::color::ColorCode;
use core::ptr;

pub(super) const BUFFER_WIDTH: usize = 80;
pub(super) const BUFFER_HEIGHT: usize = 25;

const VGA_ADDRESS: usize = 0xB8000;

#[repr(C)]
#[derive(Clone, Copy)]
struct ScreenChar {
    ascii_char: u8,
    color_code: ColorCode,
}

pub(super) struct Buffer;

impl Buffer {
    pub(super) const fn new() -> Self {
        Self {}
    }

    fn cell_ptr(row: usize, col: usize) -> *mut ScreenChar {
        assert!(row < BUFFER_HEIGHT);
        assert!(col < BUFFER_WIDTH);

        let idx = row * BUFFER_WIDTH + col;
        let addr = VGA_ADDRESS + idx * size_of::<ScreenChar>();

        ptr::without_provenance_mut(addr)
    }

    pub(super) fn write_char(
        &mut self,
        row: usize,
        col: usize,
        ascii_char: u8,
        color_code: ColorCode,
    ) {
        self.write(
            row,
            col,
            ScreenChar {
                ascii_char,
                color_code,
            },
        );
    }

    fn write(&mut self, row: usize, col: usize, ch: ScreenChar) {
        let ptr = Self::cell_ptr(row, col);

        unsafe {
            ptr::write_volatile(ptr, ch);
        }
    }

    fn read(&self, row: usize, col: usize) -> ScreenChar {
        let ptr = Self::cell_ptr(row, col);

        unsafe { ptr::read_volatile(ptr) }
    }

    fn clear_row(&mut self, row: usize, color: ColorCode) {
        for col in 0..BUFFER_WIDTH {
            self.write_char(row, col, b' ', color);
        }
    }

    pub(super) fn clear_buffer(&mut self, color: ColorCode) {
        for row in 0..BUFFER_HEIGHT {
            self.clear_row(row, color);
        }
    }

    pub(super) fn scroll_up(&mut self, color: ColorCode) {
        for row in 1..BUFFER_HEIGHT {
            for col in 0..BUFFER_WIDTH {
                self.write(row - 1, col, self.read(row, col));
            }
        }
        self.clear_row(BUFFER_HEIGHT - 1, color);
    }
}
