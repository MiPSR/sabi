use crate::buffer::TextBuffer;
use crate::input::{InputState, KeyEvent};
use crate::tui::Surface;

pub struct Vi {
    pub surface: Surface,
    pub buffer: TextBuffer,
    pub input: InputState,
}

impl Vi {
    pub fn new(surface: Surface) -> Self {
        Self {
            surface,
            buffer: TextBuffer::new(),
            input: InputState::new(),
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        match key {
            KeyEvent::Escape => self.input.insert_mode = false,
            KeyEvent::Char(byte) => {
                self.input.insert_mode = true;
                self.buffer.insert_char(byte);
            }
            KeyEvent::Enter => self.buffer.insert_newline(),
            KeyEvent::Backspace => self.buffer.backspace(),
            _ => {}
        }
    }
}
