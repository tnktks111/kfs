use super::keycode::{KeyCode, KeyEvent, KeyState};
use core::mem;

const BREAK_BIT: u8 = 0x80;
const PAUSE_TAIL: [u8; 5] = [0x1D, 0x45, 0xE1, 0x9D, 0xC5];

fn split_code(byte: u8) -> (u8, KeyState) {
    let state = if byte & BREAK_BIT == 0 {
        KeyState::Pressed
    } else {
        KeyState::Released
    };

    (byte & !BREAK_BIT, state)
}

enum State {
    Ready,
    Extended,
    Pause(usize),
}

pub(super) struct Decoder {
    state: State,
}

impl Decoder {
    pub(super) fn new() -> Self {
        Self {
            state: State::Ready,
        }
    }

    pub(super) fn feed(&mut self, byte: u8) -> Option<KeyEvent> {
        if let State::Pause(i) = self.state {
            self.state = State::Ready;
            if byte == PAUSE_TAIL[i] {
                if i + 1 == PAUSE_TAIL.len() {
                    return Some(KeyEvent {
                        code: KeyCode::Pause,
                        state: KeyState::Pressed,
                    });
                }
                self.state = State::Pause(i + 1);
                return None;
            }
        }

        match byte {
            0xE0 => {
                self.state = State::Extended;
                return None;
            }
            0xE1 => {
                self.state = State::Pause(0);
                return None;
            }
            _ => {}
        }

        let previous = mem::replace(&mut self.state, State::Ready);

        let (number, state) = split_code(byte);

        let code = match previous {
            State::Ready => base_key(number),
            State::Extended => extended_key(number),
            _ => None,
        }?;

        Some(KeyEvent { code, state })
    }
}

fn base_key(number: u8) -> Option<KeyCode> {
    use KeyCode::*;

    let code = match number {
        0x01 => Escape,
        0x02 => Digit1,
        0x03 => Digit2,
        0x04 => Digit3,
        0x05 => Digit4,
        0x06 => Digit5,
        0x07 => Digit6,
        0x08 => Digit7,
        0x09 => Digit8,
        0x0A => Digit9,
        0x0B => Digit0,
        0x0C => Minus,
        0x0D => Equal,
        0x0E => Backspace,
        0x0F => Tab,
        0x10 => Q,
        0x11 => W,
        0x12 => E,
        0x13 => R,
        0x14 => T,
        0x15 => Y,
        0x16 => U,
        0x17 => I,
        0x18 => O,
        0x19 => P,
        0x1A => LeftBracket,
        0x1B => RightBracket,
        0x1C => Enter,
        0x1D => LeftCtrl,
        0x1E => A,
        0x1F => S,
        0x20 => D,
        0x21 => F,
        0x22 => G,
        0x23 => H,
        0x24 => J,
        0x25 => K,
        0x26 => L,
        0x27 => Semicolon,
        0x28 => Apostrophe,
        0x29 => Grave,
        0x2A => LeftShift,
        0x2B => Backslash,
        0x2C => Z,
        0x2D => X,
        0x2E => C,
        0x2F => V,
        0x30 => B,
        0x31 => N,
        0x32 => M,
        0x33 => Comma,
        0x34 => Period,
        0x35 => Slash,
        0x36 => RightShift,
        0x37 => NumpadMultiply,
        0x38 => LeftAlt,
        0x39 => Space,
        0x3A => CapsLock,
        0x3B => F1,
        0x3C => F2,
        0x3D => F3,
        0x3E => F4,
        0x3F => F5,
        0x40 => F6,
        0x41 => F7,
        0x42 => F8,
        0x43 => F9,
        0x44 => F10,
        0x45 => NumLock,
        0x46 => ScrollLock,
        0x47 => Numpad7,
        0x48 => Numpad8,
        0x49 => Numpad9,
        0x4A => NumpadMinus,
        0x4B => Numpad4,
        0x4C => Numpad5,
        0x4D => Numpad6,
        0x4E => NumpadPlus,
        0x4F => Numpad1,
        0x50 => Numpad2,
        0x51 => Numpad3,
        0x52 => Numpad0,
        0x53 => NumpadPeriod,
        0x57 => F11,
        0x58 => F12,
        _ => return None,
    };

    Some(code)
}

fn extended_key(number: u8) -> Option<KeyCode> {
    use KeyCode::*;

    let code = match number {
        0x1C => NumpadEnter,
        0x1D => RightCtrl,
        0x35 => NumpadDivide,
        0x37 => PrintScreen,
        0x38 => RightAlt,
        0x47 => Home,
        0x48 => ArrowUp,
        0x49 => PageUp,
        0x4B => ArrowLeft,
        0x4D => ArrowRight,
        0x4F => End,
        0x50 => ArrowDown,
        0x51 => PageDown,
        0x52 => Insert,
        0x53 => Delete,
        0x5B => LeftMeta,
        0x5C => RightMeta,
        0x5D => Menu,
        // Print Screen の E0 2A / E0 AA もここで無視する。
        _ => return None,
    };

    Some(code)
}
