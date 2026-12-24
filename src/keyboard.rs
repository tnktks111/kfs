mod keycode;
mod layout;
mod modifiers;
mod ps2;
mod scancode;

pub(crate) use keycode::KeyCode;
pub(crate) use ps2::read_scancode;

use keycode::{KeyEvent, KeyState};
use modifiers::Modifiers;
use scancode::Decoder;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Input {
    Char(char),
    Key(KeyCode),
}

pub(crate) struct Keyboard {
    decoder: Decoder,
    modifiers: Modifiers,
}

impl Keyboard {
    pub(crate) fn new() -> Self {
        Self {
            decoder: Decoder::new(),
            modifiers: Modifiers::default(),
        }
    }

    pub(crate) fn feed(&mut self, byte: u8) -> Option<Input> {
        let event = self.decoder.feed(byte)?;

        self.process_event(event)
    }

    pub(crate) fn alt_pressed(&self) -> bool {
        self.modifiers.alt()
    }

    fn process_event(&mut self, event: KeyEvent) -> Option<Input> {
        if self.modifiers.handle_event(event) {
            return None;
        }

        if event.state == KeyState::Released {
            return None;
        }

        Some(layout::us(
            event.code,
            self.modifiers.shift(),
            self.modifiers.caps_lock(),
        ))
    }
}
