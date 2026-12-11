//! The comments of documentation of a code file in read mode (FILES-111, FILES-118): a comment is
//! one block of the code file (DOC-8). Its lines lose their comment marks, and the text renders as
//! the markdown of a note at the indent of the comment, with a bar in the dim color at its left:
//! the lines of a paragraph join and wrap, and a block of code, fenced or indented by four spaces,
//! keeps its lines in the colors of the language of the file (ADR 0039). The row of each source
//! line is the first row of what it renders in, so a line that starts a row shows its number
//! (FILES-113).
use super::fence::is_fence;
use super::split::{Parse, render_logicals};
use super::*;
use std::sync::Arc;

/// The bar at the left of a rendered comment, after its indent: no char of the text (NOTE-28).
pub const BAR: &str = "│ ";

/// The words of the info of a fence of rustdoc that name no language: its code is in the language
/// of the file.
const NO_LANGUAGE: [&str; 7] = ["rust", "ignore", "no_run", "should_panic", "compile_fail", "test_harness", "standalone_crate"];

/// The state at the start of a comment of documentation: the indent of its first line in chars,
/// the language of the file, and whether the comment is a block comment (`/** */`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DocAt {
    pub(super) indent: usize,
    pub(super) lang: String,
    pub(super) block: bool,
}

impl Parse {
    /// The state at the start of the comment of documentation whose first line is `head`, in a
    /// file of the language `lang`.
    pub(super) fn doc_start(head: &str, lang: &str) -> Parse {
        let indent = head.chars().take_while(|c| c.is_whitespace()).count();
        // A run of lines that starts inside a block comment, as one that a line with no token cut,
        // starts with its `*`.
        let block = head.trim_start().starts_with("/*") || head.trim_start().starts_with('*');
        Parse { doc: Some(Arc::new(DocAt { indent, lang: lang.to_string(), block })), ..Parse::code_file() }
    }

    /// The state is of a comment of documentation.
    pub fn is_doc(&self) -> bool {
        self.doc.is_some()
    }

    /// The state after a block of a code file from this state: a line of code keeps it, and a
    /// comment ends in the state of code, as each line of code starts (DOC-16).
    pub(super) fn after_code(&self) -> Parse {
        if self.is_doc() { Parse::code_file() } else { self.clone() }
    }
}

/// The text of the comment line `line` with no comment marks: `*/` at its end; `///`, `//!`, `/**`,
/// `/*!`, `//` or `/*` at its start, the marks of the C family of languages; in a block comment,
/// a lone `*` that starts a line, before a space or the end; and the space after the mark
/// (FILES-111).
pub fn strip(line: &str, block: bool) -> &str {
    let t = line.trim();
    let t = t.strip_suffix("*/").map_or(t, str::trim_end);
    let opened = ["///", "//!", "/**", "/*!", "//", "/*"].iter().find_map(|m| t.strip_prefix(m));
    let star = || t.strip_prefix('*').filter(|rest| block && (rest.is_empty() || rest.starts_with(' ')));
    let body = opened.or_else(star).unwrap_or(t);
    body.strip_prefix(' ').unwrap_or(body)
}

/// A line of the markdown of a comment: its text, the line of the comment that it comes from (none
/// for a fence around an indented block of code), and the chars of that line before the text.
struct Md {
    text: String,
    line: Option<usize>,
    skip: usize,
}

/// Where the scan of the markdown of a comment is: in a fence, in an indented block of code, after
/// a blank line, in a list.
struct Scan {
    fence: bool,
    code: bool,
    blank: bool,
    list: bool,
}

impl Scan {
    /// Whether the line `text` is a line of a block of code that four spaces indent, as CommonMark
    /// and rustdoc read it: after a blank line or another such line, out of a fence and out of a
    /// list, whose indented lines go on with its item. The scan takes the line in.
    fn indented(&mut self, text: &str) -> bool {
        let blank = text.trim().is_empty();
        let deep = !blank && (text.starts_with("    ") || text.starts_with('\t'));
        let code = !self.fence && deep && (self.code || (self.blank && !self.list));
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

/// The markdown of the lines `src` of a comment: each line with no comment marks, and each block of
/// code that four spaces indent in a fence, with no indent (FILES-118).
fn markdown(src: &[(String, Mark)], block: bool) -> Vec<Md> {
    let fence = || Md { text: "```".to_string(), line: None, skip: 0 };
    let mut scan = Scan { fence: false, code: false, blank: true, list: false };
    let mut out = Vec::with_capacity(src.len());
    for (i, (line, _)) in src.iter().enumerate() {
        let text = strip(line, block);
        // The text is a part of the line.
        let skip = line[..text.as_ptr() as usize - line.as_ptr() as usize].chars().count();
        let was = scan.code;
        let code = scan.indented(text);
        if code != was {
            out.push(fence());
        }
        let deep = text.strip_prefix("    ").or_else(|| text.strip_prefix('\t')).filter(|_| code);
        let body = deep.unwrap_or(text);
        out.push(Md { text: body.to_string(), line: Some(i), skip: skip + text.chars().count() - body.chars().count() });
    }
    if scan.code {
        out.push(fence());
    }
    out
}

/// The rows of the lines `src` of a comment of documentation at `width` from the state `at` of its
/// start, and the state after it, of code: its text renders as a note, at the width that the
/// indent and the bar leave, each row after them; a row of code in a fence is code (NOTE-28).
pub(super) fn render(src: &[(String, Mark)], width: usize, at: Parse) -> (Inked, Parse) {
    let doc = at.doc.clone().expect("a comment of documentation");
    let md = markdown(src, doc.block);
    let text: Vec<(String, Mark)> = md.iter().map(|l| (l.text.clone(), Mark::None)).collect();
    let indent = doc.indent.min(width / 2);
    let inner = width.saturating_sub(indent + BAR.chars().count()).max(10);
    let logicals = join(&text, false, false);
    // A fence that names no language holds code in the language of the file, in its colors.
    let heads: Vec<Logical> = logicals.iter().map(|l| Logical { text: if !l.verbatim && is_fence(&l.text) { labeled(&l.text, &doc.lang) } else { l.text.clone() }, ..*l }).collect();
    let (code, _) = code_pieces(&heads, None);
    let note = Parse { front: false, skip_title: false, title_skipped: true, skip_blank: false, fence: None, code: false, colors: true, doc: None };
    let (r, _, _) = render_logicals(&logicals, &text, inner, &note, (None, true), code);
    (framed(r, &md, indent), Parse::code_file())
}

/// The render `r` of the markdown `md` of a comment as the rows of the comment: with no row of a
/// fence around an indented block of code, each row after the indent `indent` and the bar, the
/// row and the start of each row of the lines of the comment, and no words (DOC-8).
fn framed(r: Inked, md: &[Md], indent: usize) -> Inked {
    // The rows of the fences that no line of the comment has, in order.
    let gone: Vec<usize> = md.iter().zip(&r.rows).filter(|(l, _)| l.line.is_none()).map(|(_, row)| *row).collect();
    let kept = |i: &usize| gone.binary_search(i).is_err();
    let rows = md.iter().zip(&r.rows).filter(|(l, _)| l.line.is_some()).map(|(_, row)| row - gone.partition_point(|g| g < row)).collect();
    let start = |s: Option<(usize, usize)>| s.and_then(|(t, ch)| Some((md.get(t)?.line?, ch + md[t].skip)));
    let starts: Vec<Option<(usize, usize)>> = r.starts.iter().enumerate().filter(|(i, _)| kept(i)).map(|(_, s)| start(*s)).collect();
    let code: Vec<bool> = r.code.iter().enumerate().filter(|(i, _)| kept(i)).map(|(_, c)| *c).collect();
    let lead = piece(format!("{}{BAR}", " ".repeat(indent)), Ink::of(Hue::Dim).bg(Hue::Bg));
    let framed = |row: Row| Row::of(std::iter::once(lead.clone()).chain(row.pieces()).collect()).filled(row.fill);
    let mut lines: Vec<Row> = r.lines.into_iter().enumerate().filter(|(i, _)| kept(i)).map(|(_, row)| framed(row)).collect();
    let (starts, code) = if lines.is_empty() {
        lines.push(Row::of(vec![lead]));
        (vec![Some((0, 0))], vec![false])
    } else {
        (starts, code)
    };
    Inked { words: vec![0; lines.len()], lines, rows, starts, code }
}

/// The head of the fence `text` with the language that its code is in, as the fence of a whole
/// file, where every language is on: the one that it names, else `lang`.
fn labeled(text: &str, lang: &str) -> String {
    let t = text.trim_start();
    let ticks = t.chars().take_while(|c| *c == '`').count();
    let word = t[ticks..].split([',', ' ']).next().unwrap_or("").trim();
    let named = !word.is_empty() && !NO_LANGUAGE.contains(&word) && !word.starts_with("edition");
    format!("{}{} {FILE_FENCE}", "`".repeat(ticks), if named { word } else { lang })
}

#[cfg(test)]
#[path = "doc_comment_tests.rs"]
mod tests;
