//! Code fences: Enter after an opening fence closes it (TEXT-7), Enter in a code block keeps the
//! indent, and the code mark on lines puts fences around them (TEXT-6).
use super::Editor;
use crate::text::markdown::Opener;

/// The fence at the start of a line (NOTE-54), with its indent of spaces.
fn fence(line: &str) -> Option<(&str, Opener)> {
    let body = line.trim_start_matches(' ');
    let indent = &line[..line.len() - body.len()];
    Opener::of(body)
        .filter(|_| body.starts_with(['`', '~']))
        .map(|o| (indent, o))
}

impl Editor {
    /// The code fence that is open after the rows before `row`, by the rule of read mode (NOTE-54).
    fn open_before(&self, row: usize) -> Option<Opener> {
        self.lines[..row]
            .iter()
            .fold(None, |open, l| Opener::after(open, l))
    }

    /// The cursor is at the end of a fence that opens a block, and no fence closes it: the line
    /// that closes it, with the indent of the fence.
    fn open_fence(&self) -> Option<String> {
        let (indent, opener) = fence(&self.lines[self.row])?;
        let closed = self.lines[self.row + 1..].iter().any(|l| opener.closes(l));
        let opens = self.open_before(self.row).is_none() && !closed;
        (opens && self.col == self.len(self.row)).then(|| format!("{indent}{}", opener.marks()))
    }

    /// The cursor is at the end of a fence that opens a block that no fence closes.
    pub fn opens_fence(&self) -> bool {
        self.open_fence().is_some()
    }

    /// The cursor row is inside a code block, between its fences.
    pub fn in_fence(&self) -> bool {
        self.open_before(self.row)
            .is_some_and(|o| !o.closes(&self.lines[self.row]))
    }

    /// Enter in the text: the selection goes. In prose, a fence closes, a code block keeps the
    /// indent, and a list goes on (TEXT-7, TEXT-8, TEXT-9); in code, the line keeps its indent.
    /// The new line gets the indent before the cursor: the part of the line after the cursor keeps
    /// the rest of its own (C32).
    pub fn enter(&mut self, prose: bool) {
        self.delete_selection();
        let indent: String = self.lines[self.row]
            .chars()
            .take(self.col)
            .take_while(|c| c.is_whitespace())
            .collect();
        if let Some(close) = self.open_fence().filter(|_| prose) {
            let indent: String = close.chars().take_while(|c| *c == ' ').collect();
            self.split_line(false);
            self.insert_str(&indent);
            self.lines.insert(self.row + 1, close);
        } else if prose && !self.in_fence() {
            self.split_line(true);
        } else {
            self.split_line(false);
            // The indent goes as it is: a tab stays a tab (S81-51).
            indent.chars().for_each(|c| self.insert(c));
        }
        // The closing fence is the line after the cursor.
        self.touch(self.row..self.row + 2);
    }

    /// The code mark: on a selection of more than one line, fences around its lines, or away when
    /// the lines start and end with fences (TEXT-6); else backticks (TEXT-5).
    pub fn wrap_code(&mut self) {
        let Some(((r1, _), (r2, c2))) = self.selection().filter(|((a, _), (b, _))| a != b) else {
            return self.wrap_marks("`", "`");
        };
        // A selection that ends at the start of a line does not take that line.
        let r2 = if c2 == 0 { r2 - 1 } else { r2 };
        let fenced =
            r2 > r1 && fence(&self.lines[r1]).is_some() && fence(&self.lines[r2]).is_some();
        // A text of only the two fences keeps one empty line.
        let emptied = fenced && self.lines.len() == 2;
        if fenced {
            self.lines.remove(r2);
            self.lines.remove(r1);
            if emptied {
                self.lines.push(String::new());
            }
            // The cursor at the end of the last line between the fences; with none, at the end of
            // the line before them, or at the start of the text.
            (self.row, self.col) = r2.checked_sub(2).map_or((0, 0), |row| (row, self.len(row)));
        } else {
            let indent: String = self.lines[r1].chars().take_while(|c| *c == ' ').collect();
            self.lines.insert(r2 + 1, format!("{indent}```"));
            self.lines.insert(r1, format!("{indent}```"));
            (self.row, self.col) = (r2 + 2, self.len(r2 + 2));
        }
        self.anchor = None;
        // The lines between the fences moved: from the first fence to the last one.
        self.touch(
            r1..if fenced {
                (r2 - 1).max(r1 + usize::from(emptied))
            } else {
                r2 + 3
            },
        );
    }
}
