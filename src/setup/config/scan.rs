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
        }
        header
    }

    /// `[` first on a line of code: a header outside a list. In a list, a whole header ends the
    /// list that a typo left open, when it holds a name, as `[notes]`: a value in brackets, as
    /// `[2]` or `[ "x" ]`, is an element of the list.
    fn is_header(&self, t: &str) -> bool {
        self.depth == 0 || (whole_header(t) && !value_in_brackets(t))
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
        if n == 2 {
            return i + 2;
        }
        // A string without its end quote ends with its line: a typo costs only its line.
        let mut escaped = false;
        let ends = |c: &char| {
            let end = *c == q && !escaped;
            escaped = q == '"' && *c == '\\' && !escaped;
            end
        };
        s[i + 1..].iter().position(ends).map_or(s.len(), |at| i + at + 2)
    }
}

/// A whole header on its own line, as `[notes]` or `[notes] # c`: no `=` and no `,` in it.
fn whole_header(t: &str) -> bool {
    let Some(end) = t.rfind(']') else { return false };
    let after = t[end + 1..].trim_start();
    t.starts_with('[') && (after.is_empty() || after.starts_with('#')) && !t[..end].contains(['=', ','])
}

/// The whole header `t` holds a value of TOML in place of a name: a number, a text, `true`,
/// `false`, `inf`, `nan`, a list or a table in braces.
fn value_in_brackets(t: &str) -> bool {
    let inside = t.rfind(']').map_or("", |end| &t[1..end]).trim();
    let word = matches!(inside.trim_start_matches(['+', '-']), "true" | "false" | "inf" | "nan");
    let list = inside.starts_with('[') && inside.ends_with(']') && value_in_brackets(inside);
    inside.is_empty() || word || list || inside.starts_with(|c: char| c.is_ascii_digit() || "\"'{+-".contains(c))
}

/// Which lines are table headers: a `[` first on its line, outside a list over several lines and a
/// string over several lines. A whole header ends a list that a typo left open. A string over
/// several lines that the file does not close is a typo of its line: the scan goes on after it.
pub(super) fn headers(lines: &[&str]) -> Vec<bool> {
    let mut out = Vec::with_capacity(lines.len());
    let mut scan = Scan::default();
    // The line where the open string over several lines started, and the lists open before it.
    let mut opened = None;
    while out.len() < lines.len() {
        let line = lines[out.len()];
        let line = if out.is_empty() { line.trim_start_matches('\u{feff}') } else { line };
        let was_open = scan.long.is_some();
        out.push(scan.line(line));
        if !was_open && scan.long.is_some() {
            opened = Some((out.len() - 1, scan.depth));
        }
        let open_at_end = out.len() == lines.len() && scan.long.is_some();
        if let Some((at, depth)) = opened.filter(|_| open_at_end) {
            out.truncate(at + 1);
            scan = Scan { depth, long: None };
            opened = None;
        }
    }
    out
}

#[cfg(test)]
#[path = "scan_tests.rs"]
mod tests;
