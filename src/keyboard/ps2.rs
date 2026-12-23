use crate::io::inb;

const STATUS_PORT: u16 = 0x64;
const DATA_PORT: u16 = 0x60;
const OUTPUT_BUFFER_FULL: u8 = 1 << 0;

pub(crate) fn read_scancode() -> Option<u8> {
    let status = unsafe { inb(STATUS_PORT) };

    if status & OUTPUT_BUFFER_FULL == 0 {
        return None;
    }

    Some(unsafe { inb(DATA_PORT) })
}
