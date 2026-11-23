use alloc::vec;
use alloc::vec::Vec;

pub struct TextBuffer {
    pub lines: Vec<Vec<u8>>,
    pub cursor_row: usize,
    pub cursor_col: usize,
}

impl TextBuffer {
    pub fn new() -> Self {
        Self {
            lines: vec![Vec::new()],
            cursor_row: 0,
            cursor_col: 0,
        }
    }

    pub fn insert_char(&mut self, byte: u8) {
        if self.cursor_row >= self.lines.len() {
            self.lines.push(Vec::new());
        }

        let line = &mut self.lines[self.cursor_row];
        if self.cursor_col > line.len() {
            self.cursor_col = line.len();
        }

        line.insert(self.cursor_col, byte);
        self.cursor_col += 1;
    }

    pub fn insert_newline(&mut self) {
        if self.cursor_row >= self.lines.len() {
            self.lines.push(Vec::new());
        }

        let line_len = self.lines[self.cursor_row].len();
        let split_at = self.cursor_col.min(line_len);
        let tail = self.lines[self.cursor_row].split_off(split_at);
        self.cursor_row += 1;
        self.cursor_col = 0;
        self.lines.insert(self.cursor_row, tail);
    }

    pub fn backspace(&mut self) {
        if self.cursor_row >= self.lines.len() {
            return;
        }

        if self.cursor_col > 0 {
            let line = &mut self.lines[self.cursor_row];
            if self.cursor_col <= line.len() {
                line.remove(self.cursor_col - 1);
                self.cursor_col -= 1;
            }
            return;
        }

        if self.cursor_row > 0 {
            let current = self.lines.remove(self.cursor_row);
            self.cursor_row -= 1;
            let line = &mut self.lines[self.cursor_row];
            self.cursor_col = line.len();
            line.extend(current);
        }
    }

    pub fn current_line(&self) -> &[u8] {
        self.lines
            .get(self.cursor_row)
            .map(|line| line.as_slice())
            .unwrap_or(&[])
    }

    pub fn line_count(&self) -> usize {
        self.lines.len()
    }
}
