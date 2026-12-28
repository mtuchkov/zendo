//! Typing and deleting.
use super::{Editor, list};

impl Editor {
    /// Type a char: it takes the place of the selection.
    pub fn type_char(&mut self, c: char) {
        self.delete_selection();
        self.insert(c);
    }

    /// Paste or type a text: it takes the place of the selection.
    pub fn type_str(&mut self, s: &str) {
        self.delete_selection();
        self.insert_str(s);
    }

    pub fn move_to_end(&mut self) {
        self.row = self.lines.len() - 1;
        self.col = self.len(self.row);
    }

    pub fn insert(&mut self, c: char) {
        let b = self.byte(self.row, self.col);
        self.lines[self.row].insert(b, c);
        self.col += 1;
        self.touch(self.row..self.row + 1);
    }

    pub fn insert_str(&mut self, s: &str) {
        for c in s.replace("\r\n", "\n").replace('\r', "\n").chars() {
            if c == '\n' {
                self.split_line(false)
            } else if c == '\t' {
                self.insert_str("    ")
            } else {
                self.insert(c)
            }
        }
    }

    /// Enter. With `continue_list`, a list item starts the next item, and Enter on an empty item
    /// ends the list: the item becomes an empty line, and under a line with text the cursor goes
    /// to a new line, so the next line starts a new block (TEXT-8, TEXT-9, TEXT-12).
    pub fn split_line(&mut self, continue_list: bool) {
        let item = list::marker(&self.lines[self.row])
            .filter(|(len, _)| continue_list && self.col >= *len);
        let prefix = match item {
            Some((len, _)) if len == self.len(self.row) => {
                self.lines[self.row].clear();
                self.col = 0;
                if !self.text_above() {
                    self.touch(self.row..self.row + 1);
                    return;
                }
                String::new()
            }
            Some((_, next)) => next,
            None => String::new(),
        };
        let b = self.byte(self.row, self.col);
        let tail = self.lines[self.row].split_off(b);
        self.row += 1;
        self.lines.insert(self.row, format!("{prefix}{tail}"));
        self.col = prefix.chars().count();
        self.touch(self.row - 1..self.row + 1);
    }

    /// A line with text is above the cursor: an empty line must part it from the next line.
    fn text_above(&self) -> bool {
        self.row > 0 && !self.lines[self.row - 1].trim().is_empty()
    }

    pub fn backspace(&mut self) {
        if self.col > 0 {
            let b = self.byte(self.row, self.col - 1);
            self.lines[self.row].remove(b);
            self.col -= 1;
        } else if self.row > 0 {
            let line = self.lines.remove(self.row);
            self.row -= 1;
            self.col = self.len(self.row);
            self.lines[self.row].push_str(&line);
        } else {
            return;
        }
        self.touch(self.row..self.row + 1);
    }

    pub fn delete(&mut self) {
        if self.col < self.len(self.row) {
            let b = self.byte(self.row, self.col);
            self.lines[self.row].remove(b);
        } else if self.row + 1 < self.lines.len() {
            let next = self.lines.remove(self.row + 1);
            self.lines[self.row].push_str(&next);
        } else {
            return;
        }
        self.touch(self.row..self.row + 1);
    }

    pub fn delete_word_back(&mut self) {
        if self.col == 0 {
            self.backspace();
            return;
        }
        let target = self.word_left_col();
        let a = self.byte(self.row, target);
        let b = self.byte(self.row, self.col);
        self.lines[self.row].replace_range(a..b, "");
        self.col = target;
        self.touch(self.row..self.row + 1);
    }
}
