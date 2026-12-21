use crate::io::{inb, outb};

pub(super) struct Crtc;

#[repr(u8)]
#[derive(Clone, Copy)]
pub(super) enum Register {
    CursorStart = 0x0A,
    CursorEnd = 0x0B,
    StartAddressHigh = 0x0C,
    StartAddressLow = 0x0D,
    CursorLocationHigh = 0x0E,
    CursorLocationLow = 0x0F,
}

impl Crtc {
    const INDEX_PORT: u16 = 0x3D4;
    const DATA_PORT: u16 = 0x3D5;

    pub(super) const fn new() -> Self {
        Self
    }

    pub(super) fn read(&mut self, reg: Register) -> u8 {
        unsafe {
            outb(Self::INDEX_PORT, reg as u8);
            inb(Self::DATA_PORT)
        }
    }

    pub(super) fn write(&mut self, reg: Register, value: u8) {
        unsafe {
            outb(Self::INDEX_PORT, reg as u8);
            outb(Self::DATA_PORT, value);
        }
    }
}
