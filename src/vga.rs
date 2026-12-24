mod buffer;
mod color;
mod console;
mod crtc;
mod cursor;
mod screen;

pub use color::Color;
pub(crate) use console::SCREEN_COUNT;
pub(crate) const SCREEN_CELLS: usize = BUFFER_HEIGHT * BUFFER_WIDTH;

use buffer::{BUFFER_HEIGHT, BUFFER_WIDTH, Buffer};
use console::ConsoleManager;

use crate::sync::SpinLock;
use core::fmt::{self, Write};
use crtc::Crtc;

static WRITER: SpinLock<Writer> = SpinLock::new(Writer::new());

pub(crate) fn init() {
    let mut writer = WRITER.lock();

    writer.clear_screen();
    cursor::enable(&mut writer.crtc);
}

pub(crate) fn clear_screen() {
    WRITER.lock().clear_screen();
}

pub(crate) fn backspace() {
    WRITER.lock().backspace();
}

pub(crate) fn switch_to(index: usize) {
    WRITER.lock().switch_to(index);
}

pub(crate) fn active_index() -> usize {
    WRITER.lock().consoles.active_index()
}

pub(crate) fn print(args: fmt::Arguments<'_>) -> fmt::Result {
    WRITER.lock().print(args)
}

pub(crate) fn print_panic(args: fmt::Arguments<'_>) {
    let Some(mut writer) = WRITER.try_lock() else {
        return;
    };

    writer.set_color(Color::LightRed, Color::Black);

    let _ = writer.print(args);
}

struct Writer {
    consoles: ConsoleManager,
    buffer: Buffer,
    crtc: Crtc,
}

impl Writer {
    const fn new() -> Self {
        Self {
            consoles: ConsoleManager::new(),
            buffer: Buffer::new(),
            crtc: Crtc::new(),
        }
    }

    fn clear_screen(&mut self) {
        self.consoles.current_mut().clear_screen();
        self.refresh();
    }

    fn backspace(&mut self) {
        self.consoles.current_mut().backspace();
        self.refresh();
    }

    fn set_color(&mut self, fg: Color, bg: Color) {
        self.consoles.current_mut().set_color(fg, bg);
    }

    fn print(&mut self, args: fmt::Arguments<'_>) -> fmt::Result {
        let result = self.consoles.current_mut().write_fmt(args);

        self.refresh();

        result
    }

    fn refresh(&mut self) {
        let screen = self.consoles.current();

        for (row, line) in screen.cells.iter().enumerate() {
            for (col, &cell) in line.iter().enumerate() {
                self.buffer.write(row, col, cell);
            }
        }

        let col = screen.col.min(BUFFER_WIDTH - 1);

        cursor::update(&mut self.crtc, screen.row, col);
    }

    fn switch_to(&mut self, index: usize) {
        if self.consoles.select(index) {
            self.refresh();
        }
    }
}

#[macro_export]
macro_rules! print {
    ($($arg:tt)+) => {
        $crate::vga::print(core::format_args!($($arg)+)).unwrap()
    };
}

#[macro_export]
macro_rules! println {
    () => {
        $crate::print!("\n")
    };
    ($($arg:tt)+) => {
        $crate::print!("{}\n", core::format_args!($($arg)+))
    };
}
