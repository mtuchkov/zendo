//! The line ends of write mode (TEXT-19 to TEXT-27): `write.newline` parts the blocks of
//! markdown, so that read mode shows the text before the cursor and the text after it apart;
//! `write.line_end` goes on with the block at the cursor, as the wrap of NOTE-29 does.
use super::Editor;
use super::block::{Flow, Form, Kind, bare_quote, blank, heading_lead, indent, item, quote_prefix};

/// The `>` of a quote line as a line of its own, and as the start of a line with text.
fn quote_marks(line: &str) -> (String, String) {
    let prefix = quote_prefix(line);
    let spaced = if prefix.ends_with(char::is_whitespace) {
        prefix.to_string()
    } else {
        format!("{prefix} ")
    };
    (prefix.trim_end().to_string(), spaced)
}

impl Editor {
    /// `write.newline` in prose: the line end of the block at the cursor (TEXT-8, TEXT-9,
    /// TEXT-12, TEXT-19 to TEXT-26). An empty line that it leaves the cursor on is the line of
    /// TEXT-27.
    pub fn newline(&mut self) {
        self.delete_selection();
        let version = self.version;
        match self.kind() {
            Kind::Code => self.enter(true),
            Kind::Plain => self.split_line(false),
            Kind::Empty => self.marking(version, Self::space_out),
            Kind::Ends => self.marking(version, Self::end_block),
            Kind::Prose(flow) => self.marking(version, |e| e.part(&flow)),
        }
    }

    /// `write.line_end` in prose: one line end that read mode joins, with the indent of the text
    /// of an item or the `>` of a quote (TEXT-22). Where read mode keeps the lines, and at the
    /// start of the text of a line, it is `newline`.
    pub fn line_end(&mut self) {
        self.delete_selection();
        let Kind::Prose(flow) = self.kind() else {
            return self.newline();
        };
        let (row, lead) = (self.row, self.lead(&flow, self.row));
        if matches!(flow.form, Form::Single) || self.col <= lead {
            return self.newline();
        }
        let line = &self.lines[row];
        let next = match flow.form {
            Form::Quote => quote_marks(line).1,
            Form::Item { .. } if row == flow.top => " ".repeat(lead),
            _ => indent(line).to_string(),
        };
        let (head, tail) = self.cut(row, self.col);
        let col = next.chars().count();
        self.splice(row, 1, vec![head, next + &tail]);
        (self.row, self.col) = (row + 1, col);
    }

    /// The cursor left the empty line that `newline` made, with no change of the text since:
    /// the line goes when an empty line is above or below it, and at most one empty line stays
    /// between the lines around it (TEXT-27). True when it went.
    pub fn leave_made_line(&mut self) -> bool {
        let Some((row, version)) = self.made else {
            return false;
        };
        if version == self.version && self.row == row {
            return false;
        }
        self.made = None;
        let beside = self.blank_at(row.checked_sub(1)) || self.blank_at(Some(row + 1));
        if version != self.version || self.anchor.is_some() || !beside {
            return false;
        }
        self.drop_line(row);
        let mut first = row;
        // The other empty line that the line end made goes too, not the line of the cursor.
        if row > 0 && self.blank_at(Some(row - 1)) && self.blank_at(Some(row)) {
            first = if self.row == row { row - 1 } else { row };
            self.drop_line(first);
        }
        self.col = self.col.min(self.len(self.row));
        self.changed(first..first);
        true
    }

    /// The line `r` is an empty line.
    fn blank_at(&self, r: Option<usize>) -> bool {
        r.and_then(|r| self.lines.get(r)).is_some_and(|l| blank(l))
    }

    /// The line `row` goes; the cursor stays on its line.
    fn drop_line(&mut self, row: usize) {
        self.lines.remove(row);
        if self.row > row {
            self.row -= 1;
        }
    }

    /// The line end `f` of prose; when it changed the text and left the cursor on an empty line,
    /// that line is the line of TEXT-27.
    fn marking(&mut self, version: u64, f: impl FnOnce(&mut Self)) {
        f(self);
        if self.version != version && blank(&self.lines[self.row]) {
            self.made = Some((self.row, self.version));
        }
    }

    /// The chars before the text of the line `row` of the block `flow`.
    pub(super) fn lead(&self, flow: &Flow, row: usize) -> usize {
        let line = &self.lines[row];
        match flow.form {
            Form::Quote => quote_prefix(line).chars().count(),
            Form::Single => heading_lead(line).unwrap_or(0),
            Form::Item { .. } if row == flow.top => item(line).map_or(0, |(len, _)| len),
            _ => indent(line).chars().count(),
        }
    }

    /// The line `row` cut at the char `col`.
    fn cut(&self, row: usize, col: usize) -> (String, String) {
        let (line, b) = (&self.lines[row], self.byte(row, col));
        (line[..b].to_string(), line[b..].to_string())
    }

    /// The lines `at..at + removed` replaced by `new`: the change names the new lines (DOC-7).
    fn splice(&mut self, at: usize, removed: usize, new: Vec<String>) {
        let n = new.len();
        self.lines.splice(at..at + removed, new);
        self.touch(at..at + n);
    }

    /// The empty line at the cursor gets one empty line to the text above and below it, and no
    /// other line (TEXT-21).
    fn space_out(&mut self) {
        let row = self.row;
        let text = |r: usize| self.lines.get(r).is_some_and(|l| !blank(l));
        let (above, below) = (row > 0 && text(row - 1), text(row + 1));
        if above || below {
            let line = self.lines[row].clone();
            let new = above.then(String::new).into_iter().chain([line]);
            self.splice(row, 1, new.chain(below.then(String::new)).collect());
            self.row += usize::from(above);
        }
    }

    /// An item or a quote line with no text ends the list or the quote: the line and a bare `>`
    /// above it become empty lines, and under a line with text the cursor goes to a new line
    /// (TEXT-8, TEXT-9, TEXT-12).
    fn end_block(&mut self) {
        let (row, lines) = (self.row, &self.lines);
        let quote_above = bare_quote(&lines[row]) && row > 0 && bare_quote(&lines[row - 1]);
        let text_above = row > 0 && !blank(&lines[row - 1]);
        let (at, cursor) = match (quote_above, text_above) {
            (true, _) => (row - 1, row),
            (false, true) => (row, row + 1),
            (false, false) => (row, row),
        };
        let mut new = vec![String::new(); cursor - at + 1];
        if lines.get(row + 1).is_some_and(|l| !blank(l)) {
            new.push(String::new());
        }
        self.splice(at, row + 1 - at, new);
        (self.row, self.col) = (cursor, 0);
    }

    /// A line end in a block of prose: at the start of a paragraph, a heading or a quote a new
    /// line above it (TEXT-20); else the block parts at the cursor, and the part after it is a new
    /// paragraph, a new paragraph of the quote or the next item (TEXT-8, TEXT-9, TEXT-12,
    /// TEXT-19, TEXT-23 to TEXT-25).
    fn part(&mut self, flow: &Flow) {
        let (row, col) = (self.row, self.col);
        let items = matches!(flow.form, Form::Item { .. });
        if row == flow.top && col <= self.lead(flow, row) && !items {
            return self.open_above(flow);
        }
        // The end of a line that more lines of the block follow parts before the next line.
        let (r, c) = if col == self.len(row) && row < flow.bottom {
            (row + 1, self.lead(flow, row + 1))
        } else {
            (row, col.max(self.lead(flow, row)))
        };
        let keep = c > self.lead(flow, r) || (items && r == flow.top);
        let (head, tail) = self.cut(r, c);
        let (sep, next, makes_item) = self.boundary(flow, r, tail.is_empty() && r == flow.bottom);
        let gap = !makes_item
            && tail.is_empty()
            && self
                .lines
                .get(r + 1)
                .is_some_and(|l| !blank(l) && !bare_quote(l));
        let (cursor, col) = (r + usize::from(keep) + sep.len(), next.chars().count());
        let new = keep.then_some(head).into_iter().chain(sep);
        let new = new.chain([next + &tail]).chain(gap.then(String::new));
        self.splice(r, 1, new.collect());
        (self.row, self.col) = (cursor, col);
    }

    /// The lines between the two parts of the block `flow` at its line `row`, the start of the
    /// second part, and whether that part is a new item; `last`: the part is at the end of the
    /// block.
    fn boundary(&self, flow: &Flow, row: usize, last: bool) -> (Vec<String>, String, bool) {
        let line = &self.lines[row];
        match &flow.form {
            Form::Item { next, loose } => (
                loose.then(String::new).into_iter().collect(),
                next.clone(),
                true,
            ),
            Form::Later { next } if last => (vec![String::new()], next.clone(), true),
            Form::Quote => {
                let (sep, next) = quote_marks(line);
                (vec![sep], next, false)
            }
            Form::Single => (vec![String::new()], String::new(), false),
            _ => (vec![String::new()], indent(line).to_string(), false),
        }
    }

    /// The first line of a paragraph, a heading or a quote opens a new line above the block,
    /// with one empty line between, and one to the text above (TEXT-20).
    fn open_above(&mut self, flow: &Flow) {
        let row = self.row;
        let line = self.lines[row].clone();
        let (sep, lead) = match flow.form {
            Form::Quote => quote_marks(&line),
            Form::Single => (String::new(), String::new()),
            _ => (String::new(), indent(&line).to_string()),
        };
        let gap = row
            .checked_sub(1)
            .map(|r| &self.lines[r])
            .is_some_and(|l| !blank(l) && !bare_quote(l));
        let col = lead.chars().count();
        let new = gap.then(String::new).into_iter().chain([lead, sep, line]);
        self.splice(row, 1, new.collect());
        (self.row, self.col) = (row + usize::from(gap), col);
    }
}
