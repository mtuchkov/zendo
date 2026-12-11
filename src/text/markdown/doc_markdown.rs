//! The markdown of a comment of documentation (FILES-111, FILES-118): the text of each line with no
//! comment marks, the lines of the blocks of code that four spaces indent, as CommonMark and rustdoc
//! read them, and no first or last line of only marks.
use super::super::fence::is_fence;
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

/// Where the scan of the markdown of a comment is: in a fence, in an indented block of code, after
/// a blank line, in a list.
struct Scan {
    fence: bool,
    code: bool,
    blank: bool,
    list: bool,
}

/// Whether the text `text` is indented by four spaces or a tab.
fn deep(text: &str) -> bool {
    !text.trim().is_empty() && (text.starts_with("    ") || text.starts_with('\t'))
}

impl Scan {
    /// Whether the line `text` is a line of a block of code that four spaces indent: after a blank
    /// line or in such a block, out of a fence and out of a list, whose indented lines go on with
    /// its item; a blank line in the block is a line of it when `more`, a deep line comes after it
    /// before any other text. The scan takes the line in.
    fn indented(&mut self, text: &str, more: bool) -> bool {
        let blank = text.trim().is_empty();
        let opens = deep(text) && (self.code || (self.blank && !self.list));
        let code = !self.fence && (opens || (blank && self.code && more));
        let prose = !code && !blank && !self.fence;
        if prose && bullet(text.trim_start()).is_some() {
            self.list = true;
        } else if prose && self.blank && !text.starts_with([' ', '\t']) {
            self.list = false;
        }
        if !code && is_fence(text) {
            self.fence = !self.fence;
        }
        (self.code, self.blank) = (code, blank);
        code
    }
}

/// Whether the line `line` of a block comment has no mark: no `/*` that opens it and no lone `*`.
fn bare(line: &str) -> bool {
    let t = line.trim();
    let star = t.strip_prefix('*').is_some_and(|rest| rest.is_empty() || rest.starts_with([' ', '/']));
    !t.is_empty() && !t.starts_with("/*") && !star
}

/// The text of the line `line` of a comment, and the chars of the line before it: with no marks,
/// and a line with no mark in a block comment with only the indent `common` of all such lines
/// taken away, so that its own indent stays (FILES-118).
fn text_of(line: &str, block: bool, common: Option<usize>) -> (&str, usize) {
    let text = match common.filter(|_| bare(line)) {
        Some(n) => {
            let lead: usize = line.chars().take(n).take_while(|c| c.is_whitespace()).map(char::len_utf8).sum();
            let t = line[lead..].trim_end();
            t.strip_suffix("*/").map_or(t, str::trim_end)
        }
        None => strip(line, block),
    };
    // The text is a part of the line.
    (text, line[..text.as_ptr() as usize - line.as_ptr() as usize].chars().count())
}

/// The markdown of the lines `src` of a comment, with no first or last line of only marks; each
/// line of an indented block of code with no indent (FILES-111, FILES-118).
pub(super) fn markdown(src: &[(String, Mark)], block: bool) -> Vec<Md> {
    let indent = |l: &str| l.chars().take_while(|c| c.is_whitespace()).count();
    let common = src.iter().map(|(l, _)| l.as_str()).filter(|l| block && bare(l)).map(indent).min();
    let texts: Vec<(&str, usize)> = src.iter().map(|(l, _)| text_of(l, block, common)).collect();
    // For each line, whether the next line with text after it is deep.
    let mut more = vec![false; texts.len()];
    texts.iter().enumerate().rev().fold(false, |next, (i, (t, _))| {
        more[i] = next;
        if t.trim().is_empty() { next } else { deep(t) }
    });
    let mut scan = Scan { fence: false, code: false, blank: true, list: false };
    let out = texts.iter().zip(more).enumerate().map(|(i, (&(text, skip), more))| {
        let code = scan.indented(text, more);
        let body = text.strip_prefix("    ").or_else(|| text.strip_prefix('\t')).filter(|_| code).unwrap_or(text);
        Md { text: body.to_string(), line: i, skip: skip + text.chars().count() - body.chars().count(), code }
    });
    let mut out: Vec<Md> = out.collect();
    let marks = |l: &Md| l.text.trim().is_empty() && !l.code;
    let first = out.iter().position(|l| !marks(l)).unwrap_or(out.len());
    let last = out.iter().rposition(|l| !marks(l)).map_or(first, |i| i + 1);
    out.truncate(last);
    out.drain(..first);
    out
}
