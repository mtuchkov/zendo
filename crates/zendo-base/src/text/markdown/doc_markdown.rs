//! The markdown of a comment of documentation (FILES-119, FILES-125): the text of each line with no
//! comment marks, the lines of the blocks of code that four spaces indent, as CommonMark and rustdoc
//! read them, also in an item of a list and not in a table, and no first or last line of only
//! marks.
use super::super::Opener;
use super::super::table_find::Finder;
use super::super::{Mark, bullet};
use super::strip;

/// A line of the markdown of a comment: its text, the line of the comment that it comes from, the
/// chars of that line before the text, and whether it is a line of an indented block of code.
pub(super) struct Md {
    pub(super) text: String,
    pub(super) line: usize,
    pub(super) skip: usize,
    pub(super) code: bool,
}

/// Where the scan of the markdown of a comment is: in a fence, in an indented block of code and
/// its indent, after a blank line, in an item of a list and the indent of its text.
struct Scan {
    fence: Option<Opener>,
    code: Option<usize>,
    blank: bool,
    list: Option<usize>,
}

/// The columns of the indent of the text `text`, a tab four of them; none for a blank text.
fn columns(text: &str) -> Option<usize> {
    let lead = text
        .chars()
        .take_while(|c| c.is_whitespace())
        .map(width)
        .sum();
    (!text.trim().is_empty()).then_some(lead)
}

/// The columns of the char `c` in an indent: four of a tab, one of any other.
fn width(c: char) -> usize {
    if c == '\t' { 4 } else { 1 }
}

/// The text `text` with no more than `n` columns of its indent.
fn dedent(text: &str, n: usize) -> &str {
    let mut cols = 0;
    let mut stop = |c: char| {
        let past = cols >= n || !c.is_whitespace();
        cols += width(c);
        past
    };
    &text[text
        .char_indices()
        .find(|(_, c)| stop(*c))
        .map_or(text.len(), |(i, _)| i)..]
}

impl Scan {
    /// The indent that a line of a block of code takes away when the line `text` is one: four
    /// columns, and in an item of a list four more than the text of the item, as CommonMark and
    /// rustdoc read it. A block opens after a blank line, out of a fence; a blank line in it is a
    /// line of it when the next line with text after it, of the indent `next`, is of the block too.
    /// No block opens in a `table`. The scan takes the line in.
    fn indented(&mut self, text: &str, next: Option<usize>, table: bool) -> Option<usize> {
        let blank = text.trim().is_empty();
        let need = self.code.unwrap_or(self.list.map_or(4, |item| item + 4));
        let deep = columns(text).is_some_and(|c| c >= need);
        let opens = deep && (self.code.is_some() || self.blank);
        let goes_on = blank && self.code.is_some() && next.is_some_and(|c| c >= need);
        let code = (self.fence.is_none() && !table && (opens || goes_on)).then_some(need);
        let prose = code.is_none() && !blank && self.fence.is_none() && !table;
        if let Some(rest) = bullet(text.trim_start()).filter(|_| prose) {
            self.list = Some(text[..text.len() - rest.len()].chars().map(width).sum());
        } else if prose && self.blank && !text.starts_with([' ', '\t']) {
            self.list = None;
        }
        if code.is_none() && !table {
            self.fence = Opener::after(self.fence, text);
        }
        (self.code, self.blank) = (code, blank);
        code
    }
}

/// Whether the line `line` of a block comment has no mark: no `/*` that opens it and no lone `*`.
fn bare(line: &str) -> bool {
    let t = line.trim();
    let star = t
        .strip_prefix('*')
        .is_some_and(|rest| rest.is_empty() || rest.starts_with([' ', '/']));
    !t.is_empty() && !t.starts_with("/*") && !star
}

/// The text of the line `line` of a comment, and the chars of the line before it: with no marks,
/// and a line with no mark in a block comment with only the indent `common` of all such lines
/// taken away, so that its own indent stays (FILES-125).
fn text_of(line: &str, block: bool, common: Option<usize>) -> (&str, usize) {
    let text = match common.filter(|_| bare(line)) {
        Some(n) => {
            let lead: usize = line
                .chars()
                .take(n)
                .take_while(|c| c.is_whitespace())
                .map(char::len_utf8)
                .sum();
            let t = line[lead..].trim_end();
            t.strip_suffix("*/").map_or(t, str::trim_end)
        }
        None => strip(line, block),
    };
    // The text is a part of the line.
    (
        text,
        line[..text.as_ptr() as usize - line.as_ptr() as usize]
            .chars()
            .count(),
    )
}

/// The markdown of the lines `src` of a comment, with no first or last line of only marks; each
/// line of an indented block of code with no indent (FILES-119, FILES-125).
pub(super) fn markdown(src: &[(String, Mark)], block: bool) -> Vec<Md> {
    let indent = |l: &str| l.chars().take_while(|c| c.is_whitespace()).count();
    let common = src
        .iter()
        .map(|(l, _)| l.as_str())
        .filter(|l| block && bare(l))
        .map(indent)
        .min();
    let texts: Vec<(&str, usize)> = src.iter().map(|(l, _)| text_of(l, block, common)).collect();
    // For each line, the indent of the next line with text after it.
    let mut next = vec![None; texts.len()];
    texts
        .iter()
        .enumerate()
        .rev()
        .fold(None, |after, (i, (t, _))| {
            next[i] = after;
            columns(t).or(after)
        });
    let strs: Vec<&str> = texts.iter().map(|t| t.0).collect();
    let (mut finder, mut table_end) = (Finder::default(), 0);
    let mut scan = Scan {
        fence: None,
        code: None,
        blank: true,
        list: None,
    };
    let out = texts
        .iter()
        .zip(next)
        .enumerate()
        .map(|(i, (&(text, skip), next))| {
            // A table that starts at a line of text with no indent of code holds its lines (NOTE-46).
            if i >= table_end && scan.fence.is_none() && columns(text).is_some_and(|c| c < 4) {
                table_end = finder
                    .find(&strs[..], i, false)
                    .map_or(0, |m| i + m.parts.len());
            }
            let code = scan.indented(text, next, i < table_end);
            let body = code.map_or(text, |n| dedent(text, n));
            Md {
                text: body.to_string(),
                line: i,
                skip: skip + text.chars().count() - body.chars().count(),
                code: code.is_some(),
            }
        });
    let mut out: Vec<Md> = out.collect();
    let marks = |l: &Md| l.text.trim().is_empty() && !l.code;
    let first = out.iter().position(|l| !marks(l)).unwrap_or(out.len());
    let last = out.iter().rposition(|l| !marks(l)).map_or(first, |i| i + 1);
    out.truncate(last);
    out.drain(..first);
    out
}
