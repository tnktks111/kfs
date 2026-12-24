use super::{KeyCode, KeyEvent, KeyState};

#[derive(Default)]
pub(super) struct Modifiers {
    left_shift: bool,
    right_shift: bool,
    left_alt: bool,
    right_alt: bool,
    caps_lock: bool,
    caps_down: bool,
}

impl Modifiers {
    pub(super) fn shift(&self) -> bool {
        self.left_shift || self.right_shift
    }

    pub(super) fn alt(&self) -> bool {
        self.left_alt || self.right_alt
    }

    pub(super) fn caps_lock(&self) -> bool {
        self.caps_lock
    }

    pub(super) fn handle_event(&mut self, event: KeyEvent) -> bool {
        let pressed = matches!(event.state, KeyState::Pressed);

        match event.code {
            KeyCode::LeftShift => self.left_shift = pressed,
            KeyCode::RightShift => self.right_shift = pressed,
            KeyCode::LeftAlt => self.left_alt = pressed,
            KeyCode::RightAlt => self.right_alt = pressed,
            KeyCode::CapsLock => {
                if pressed && !self.caps_down {
                    self.caps_lock = !self.caps_lock;
                }

                self.caps_down = pressed;
            }
            _ => return false,
        }

        true
    }
}
