//! The table headers of a config file (docs/zendo/cli/cli.md, CMD-17): zendo reads a config with
//! an error block by block, so it finds the headers itself. It follows the strings of TOML over the
//! lines, with their escapes, so a `[` or a quote in a string, a comment or a list starts nothing.

/// A string over several lines.
#[derive(Clone, Copy, PartialEq)]
enum Long {
    /// `"""`: a `\` takes the meaning from the next char.
    Basic,
    /// `'''`: no escapes.
    Literal,
}

/// The state of the scan between two lines.
#[derive(Default)]
struct Scan {
    /// The lists in brackets that are open.
    depth: usize,
    /// The string over several lines that is open.
    long: Option<Long>,
    /// The last char of code on the lines before, without blanks and comments: `,` or `[` lets a
    /// list go on in the next line.
    last: Option<char>,
}

/// The number of `q` at the start of `s`.
fn run(s: &[char], q: char) -> usize {
    s.iter().take_while(|c| **c == q).count()
}

impl Scan {
    /// Scan one line. True for a table header: a `[` first on the line, in the code.
    fn line(&mut self, line: &str) -> bool {
        let s: Vec<char> = line.chars().collect();
        let header = self.long.is_none() && line.trim_start().starts_with('[') && self.is_header(line.trim());
        let mut i = 0;
        while i < s.len() {
            i = self.char_at(&s, i);
        }
        // A header line is no list: its brackets are the brackets of its name.
        if header {
            self.depth = 0;
            self.last = None;
        }
        header
    }

    /// `[` first on a line of code: a header outside a list. In a list, a line that is a whole
    /// header is one when the list cannot go on there: the line before ends without `,` or `[`,
    /// as after a typo that left the list open.
    fn is_header(&self, t: &str) -> bool {
        self.depth == 0 || (whole_header(t) && !matches!(self.last, Some(',' | '[')))
    }

    /// Go over the char at `i` of `s`, and what it starts; the index after it.
    fn char_at(&mut self, s: &[char], i: usize) -> usize {
        match self.long {
            Some(Long::Basic) if s[i] == '\\' => i + 2,
            Some(Long::Basic) => self.close(s, i, '"'),
            Some(Long::Literal) => self.close(s, i, '\''),
            None => self.code(s, i),
        }
    }

    /// In a string over several lines that the quote `q` closes: three of them close it, and up
    /// to two more before them are a part of the string.
    fn close(&mut self, s: &[char], i: usize, q: char) -> usize {
        let n = run(&s[i..], q);
        if n >= 3 {
            self.long = None;
            self.last = Some(q);
        }
        i + n.max(1)
    }

    /// A char of code.
    fn code(&mut self, s: &[char], i: usize) -> usize {
        let c = s[i];
        match c {
            '#' => return s.len(),
            '"' | '\'' => return self.string(s, i, c),
            '[' => self.depth += 1,
            ']' => self.depth = self.depth.saturating_sub(1),
            _ => {}
        }
        if !c.is_whitespace() {
            self.last = Some(c);
        }
        i + 1
    }

    /// A string that starts with the quote `q` at `i`: `"""` or `'''` opens one over several lines,
    /// `""` and `''` are empty, one quote opens one that ends on its line. The index after it.
    fn string(&mut self, s: &[char], i: usize, q: char) -> usize {
        let n = run(&s[i..], q);
        if n >= 3 {
            self.long = Some(if q == '"' { Long::Basic } else { Long::Literal });
            return i + 3;
        }
        self.last = Some(q);
        if n == 2 {
            return i + 2;
        }
        let mut j = i + 1;
        while j < s.len() && s[j] != q {
            j += if q == '"' && s[j] == '\\' { 2 } else { 1 };
        }
        // A string without its end quote ends with its line: a typo costs only its line.
        j + 1
    }
}

/// A whole header on its own line, as `[notes]`: no `=` and no `,` before its end.
fn whole_header(t: &str) -> bool {
    let t = t.split(" #").next().unwrap_or(t).trim_end();
    t.starts_with('[') && t.ends_with(']') && !t.contains(['=', ','])
}

/// Which lines are table headers: a `[` first on its line, outside a list over several lines and a
/// string over several lines. A whole header ends a list that a typo left open.
pub(super) fn headers(lines: &[&str]) -> Vec<bool> {
    let mut scan = Scan::default();
    lines.iter().map(|l| scan.line(l)).collect()
}

#[cfg(test)]
#[path = "scan_tests.rs"]
mod tests;
