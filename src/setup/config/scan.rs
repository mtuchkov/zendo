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
    /// The tables in braces that are open: TOML 1.1 lets one go over several lines.
    braces: usize,
}

/// The deepest list where zendo checks that a line goes on with the list: the TOML reader reads no
/// deeper one.
const DEEPEST: usize = 80;

/// The number of `q` at the start of `s`.
fn run(s: &[char], q: char) -> usize {
    s.iter().take_while(|c| **c == q).count()
}

impl Scan {
    /// Scan one line from its char `from`. True for a table header: a `[` first on the line, in
    /// the code.
    fn line(&mut self, line: &str, from: usize) -> bool {
        let s: Vec<char> = line.chars().collect();
        let (in_code, depth, last) = (self.long.is_none() && from == 0, self.depth, self.last);
        self.opened = None;
        let mut i = from;
        while i < s.len() {
            i = self.char_at(&s, i);
        }
        let code = code_of(line).trim();
        // A header line opens no string over several lines.
        let list = List { depth, after: self.depth, goes_on: matches!(last, Some(',' | '[')) };
        let header = in_code && code.starts_with('[') && self.opened.is_none() && is_header(code, list);
        // A header line is no list: its brackets are the brackets of its name.
        if header {
            (self.depth, self.last, self.braces) = (0, None, 0);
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
            '{' => self.braces += 1,
            '}' => self.braces = self.braces.saturating_sub(1),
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

/// The char after the end of a string over several lines that the quote `q` closes, on a line
/// that starts in the string; None when it does not end there.
fn end_in(line: &str, q: char) -> Option<usize> {
    let s: Vec<char> = line.chars().collect();
    let mut i = 0;
    while i < s.len() {
        let n = run(&s[i..], q);
        match s[i] {
            '\\' if q == '"' => i += 2,
            _ if n >= 3 => return Some(i + n),
            _ => i += n.max(1),
        }
    }
    None
}

/// TOML lets only a blank, a comment, `,`, `]` or `}` stand after the end of a string over several
/// lines: true when the end at the char `at` of `line` is such an end.
fn ends_well(line: &str, at: usize) -> bool {
    line.chars().skip(at).find(|c| !c.is_whitespace()).is_none_or(|c| ",]}#".contains(c))
}

/// For each kind of quote, the next line from each line where a string over several lines ends,
/// and the char after its end.
fn ends(lines: &[&str]) -> [Vec<Option<(usize, usize)>>; 2] {
    ['"', '\''].map(|q| {
        let mut next = vec![None; lines.len() + 1];
        for i in (0..lines.len()).rev() {
            next[i] = end_in(lines[i], q).map(|at| (i, at)).or(next[i + 1]);
        }
        next
    })
}

/// Which lines are table headers: a `[` first on its line, outside a list over several lines and a
/// string over several lines. A whole header ends a list that a typo left open. A string over
/// several lines that the file does not close, or that ends with code after its end, is a typo of
/// its line: the scan goes on after it, with the lists as they were before it.
pub(super) fn headers(lines: &[&str]) -> Vec<bool> {
    let next = ends(lines);
    let mut out = vec![false; lines.len()];
    let mut scan = Scan::default();
    let (mut i, mut from) = (0, 0);
    while i < lines.len() {
        let line = if i == 0 { lines[0].trim_start_matches('\u{feff}') } else { lines[i] };
        out[i] |= scan.line(line, from) && from == 0;
        from = 0;
        let (Some(long), Some((depth, last))) = (scan.long, scan.opened) else {
            i += 1;
            continue;
        };
        // The string goes on to the next line where it ends: the lines between are in it.
        let q = if long == Long::Basic { 0 } else { 1 };
        match next[q][i + 1] {
            Some((m, at)) if ends_well(lines[m], at) => {
                (scan.long, scan.last) = (None, Some(['"', '\''][q]));
                (i, from) = (m, at);
            }
            _ => {
                scan = Scan { depth, last, ..Scan::default() };
                i += 1;
            }
        }
    }
    out
}

/// The number of lines of the setting that starts at each line: more than one for a list or a text
/// over several lines that closes before the next header. A setting that a typo leaves open has
/// one line, as a line that is no setting.
pub(super) fn sizes(lines: &[&str]) -> Vec<usize> {
    let is = headers(lines);
    let mut out = vec![1; lines.len()];
    let (mut scan, mut start) = (Scan::default(), None);
    for (i, line) in lines.iter().enumerate() {
        if is[i] {
            (scan, start) = (Scan::default(), None);
            continue;
        }
        let closed = |s: &Scan| s.depth == 0 && s.braces == 0 && s.long.is_none();
        if closed(&scan) {
            start = Some(i);
        }
        scan.line(line, 0);
        if closed(&scan) {
            start.take().into_iter().for_each(|s| out[s] = i - s + 1);
        }
    }
    out
}

#[cfg(test)]
#[path = "scan_tests.rs"]
mod tests;
