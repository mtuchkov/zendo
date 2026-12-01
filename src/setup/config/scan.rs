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
    /// Where the last line opened a string over several lines: the lists that were open, and the
    /// last char of code before it.
    opened: Option<(usize, Option<char>)>,
    /// The last char of code, without blanks and comments: after `,` or `[` a list goes on.
    last: Option<char>,
}

/// The deepest list where zendo checks that a line goes on with the list: a deeper one is no
/// config of zendo, and the check reads the whole depth.
const DEEPEST: usize = 64;

/// The number of `q` at the start of `s`.
fn run(s: &[char], q: char) -> usize {
    s.iter().take_while(|c| **c == q).count()
}

impl Scan {
    /// Scan one line. True for a table header: a `[` first on the line, in the code.
    fn line(&mut self, line: &str) -> bool {
        let s: Vec<char> = line.chars().collect();
        let code = code_of(line).trim();
        let (in_code, depth, last) = (self.long.is_none(), self.depth, self.last);
        self.opened = None;
        let mut i = 0;
        while i < s.len() {
            i = self.char_at(&s, i);
        }
        // A header line opens no string over several lines.
        let list = List { depth, after: self.depth, goes_on: matches!(last, Some(',' | '[')) };
        let header = in_code && code.starts_with('[') && self.opened.is_none() && is_header(code, list);
        // A header line is no list: its brackets are the brackets of its name.
        if header {
            (self.depth, self.last) = (0, None);
        }
        header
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
            (self.long, self.last) = (None, Some(q));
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
        let before = self.last.replace(q);
        if n >= 3 {
            self.long = Some(if q == '"' { Long::Basic } else { Long::Literal });
            self.opened = Some((self.depth, before));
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

/// The code of a line that starts in the code, without its comment: a `#` in a string is no
/// comment.
fn code_of(line: &str) -> &str {
    let (mut quote, mut escaped) = (None, false);
    let comment = |&(_, c): &(usize, char)| {
        let starts = quote.is_none() && c == '#';
        match quote {
            Some('"') if escaped => escaped = false,
            Some('"') if c == '\\' => escaped = true,
            Some(q) if c == q => quote = None,
            None if c == '"' || c == '\'' => quote = Some(c),
            _ => {}
        }
        starts
    };
    line.char_indices().find(comment).map_or(line, |(at, _)| &line[..at])
}

/// The lists around a line: open before it and after it, and whether the list can go on with a
/// value there, after a `,` or a `[`.
struct List {
    depth: usize,
    after: usize,
    goes_on: bool,
}

/// `[` first on a line of code `t`, without its comment: a header outside a list. In a list, a
/// whole header, as `[notes]`, ends the list that a typo left open, unless the list can go on
/// there and a TOML reader reads the line as the next values of the list, as `[2]` or `[[1]`.
fn is_header(t: &str, list: List) -> bool {
    let whole = t.starts_with('[') && t.ends_with(']') && !t.contains(['=', ',']);
    let values = || {
        let text = format!("v = {}{t}{}\n", "[".repeat(list.depth), "]".repeat(list.after));
        list.depth.max(list.after) <= DEEPEST && text.parse::<toml::Table>().is_ok()
    };
    list.depth == 0 || (whole && !(list.goes_on && values()))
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
        out.push(scan.line(line));
        if let Some((depth, last)) = scan.opened.filter(|_| scan.long.is_some()) {
            opened = Some((out.len() - 1, depth, last));
        }
        let open_at_end = out.len() == lines.len() && scan.long.is_some();
        // The list goes on after the line as it was before the text, which is a typo.
        if let Some((at, depth, last)) = opened.filter(|_| open_at_end) {
            out.truncate(at + 1);
            scan = Scan { depth, last, ..Scan::default() };
            opened = None;
        }
    }
    out
}

#[cfg(test)]
#[path = "scan_tests.rs"]
mod tests;
