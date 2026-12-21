use super::buffer::{BUFFER_HEIGHT, BUFFER_WIDTH};
use super::crtc::{Crtc, Register};

const DISABLE: u8 = 1 << 5;

pub(super) fn enable(crtc: &mut Crtc) {
    let start = crtc.read(Register::CursorStart);
    let end = crtc.read(Register::CursorEnd);

    crtc.write(Register::CursorEnd, (end & 0xE0) | 15);
    crtc.write(Register::CursorStart, (start & 0xC0) | 14);
}

pub(super) fn disable(crtc: &mut Crtc) {
    let value = crtc.read(Register::CursorStart);
    crtc.write(Register::CursorStart, value | DISABLE);
}

pub(super) fn update(crtc: &mut Crtc, row: usize, col: usize) {
    assert!(row < BUFFER_HEIGHT);
    assert!(col < BUFFER_WIDTH);

    let pos = (row * BUFFER_WIDTH + col) as u16;
    let [high, low] = pos.to_be_bytes();

    crtc.write(Register::CursorLocationHigh, high);
    crtc.write(Register::CursorLocationLow, low);
}
