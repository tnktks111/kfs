use super::screen::Screen;

pub(crate) const SCREEN_COUNT: usize = 4;

pub(super) struct ConsoleManager {
    screens: [Screen; SCREEN_COUNT],
    active: usize,
}

impl ConsoleManager {
    pub(super) const fn new() -> Self {
        Self {
            screens: [const { Screen::new() }; SCREEN_COUNT],
            active: 0,
        }
    }

    pub(super) fn current(&self) -> &Screen {
        &self.screens[self.active]
    }

    pub(super) fn current_mut(&mut self) -> &mut Screen {
        &mut self.screens[self.active]
    }

    pub(super) fn select(&mut self, index: usize) -> bool {
        if index >= SCREEN_COUNT || index == self.active {
            return false;
        }

        self.active = index;

        true
    }

    pub(super) fn active_index(&self) -> usize {
        self.active
    }
}
