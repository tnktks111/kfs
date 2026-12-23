mod keycode;
mod layout;
mod ps2;
mod scancode;

pub(crate) use keycode::KeyCode;
pub(crate) use ps2::read_scancode;

use keycode::{KeyEvent, KeyState};
use scancode::Decoder;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Input {
    Char(char),
    Key(KeyCode),
}

pub(crate) struct Keyboard {
    decoder: Decoder,
    left_shift: bool,
    right_shift: bool,
    caps_lock: bool,
    caps_down: bool,
}

impl Keyboard {
    pub(crate) fn new() -> Self {
        Self {
            decoder: Decoder::new(),
            left_shift: false,
            right_shift: false,
            caps_lock: false,
            caps_down: false,
        }
    }

    pub(crate) fn feed(&mut self, byte: u8) -> Option<Input> {
        let event = self.decoder.feed(byte)?;

        self.process_event(event)
    }

    fn process_event(&mut self, event: KeyEvent) -> Option<Input> {
        let pressed = matches!(event.state, KeyState::Pressed);

        match event.code {
            KeyCode::LeftShift => {
                self.left_shift = pressed;
            }

            KeyCode::RightShift => {
                self.right_shift = pressed;
            }

            KeyCode::CapsLock => {
                if pressed && !self.caps_down {
                    self.caps_lock = !self.caps_lock;
                }

                self.caps_down = pressed;
            }

            code if pressed => {
                let shift = self.left_shift || self.right_shift;

                return Some(layout::us(code, shift, self.caps_lock));
            }

            _ => {}
        }

        None
    }
}
