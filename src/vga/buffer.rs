use super::color::ColorCode;
use core::ptr;

pub(super) const BUFFER_WIDTH: usize = 80;
pub(super) const BUFFER_HEIGHT: usize = 25;

const VGA_ADDRESS: usize = 0xB8000;

#[repr(C)]
#[derive(Clone, Copy)]
pub(super) struct ScreenChar {
    pub(super) ascii_char: u8,
    pub(super) color_code: ColorCode,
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

    pub(super) fn write(&mut self, row: usize, col: usize, ch: ScreenChar) {
        let ptr = Self::cell_ptr(row, col);

        unsafe {
            ptr::write_volatile(ptr, ch);
        }
    }
}
