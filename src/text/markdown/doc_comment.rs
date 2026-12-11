//! The comments of documentation of a code file in read mode (FILES-111): each line of such a
//! comment renders as a line of a note, with no comment marks, at the indent of the comment, with a
//! bar in the dim color at its left; a code fence in the comment takes the colors of the language
//! of the file. A line is a block of the code file (DOC-8): the state of the parse at its start
//! carries the code fence that is open in its comment (DOC-16). Each line keeps rows of its own, so
//! each source line starts a row, which shows its number (FILES-113).
use super::fence::{Fence, is_fence};
use super::split::{Parse, render_from};
use super::*;
use std::sync::Arc;

/// The bar at the left of a rendered comment, after its indent: no char of the text (NOTE-28).
pub const BAR: &str = "│ ";

/// The words of the info of a fence of rustdoc that name no language: its code is in the language
/// of the file.
const NO_LANGUAGE: [&str; 7] = ["rust", "ignore", "no_run", "should_panic", "compile_fail", "test_harness", "standalone_crate"];

/// The state of a line of a comment of documentation at its start: the indent of its comment in
/// chars, the language of the file, whether the comment is a block comment (`/** */`), and whether
/// it is the first line of its comment, whose state does not come from the line before.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DocAt {
    pub(super) indent: usize,
    pub(super) lang: String,
    pub(super) block: bool,
    pub(super) first: bool,
}

impl Parse {
    /// The state at the start of the first line `head` of a comment of documentation, in a file of
    /// the language `lang`.
    pub(super) fn doc_start(head: &str, lang: &str) -> Parse {
        let indent = head.chars().take_while(|c| c.is_whitespace()).count();
        // A run of lines that starts inside a block comment, as one that a line with no token cut,
        // starts with its `*`.
        let block = head.trim_start().starts_with("/*") || head.trim_start().starts_with('*');
        Parse { doc: Some(Arc::new(DocAt { indent, lang: lang.to_string(), block, first: true })), ..Parse::code_file() }
    }

    /// The state is of a line of a comment of documentation.
    pub fn is_doc(&self) -> bool {
        self.doc.is_some()
    }

    /// The state is of a line of a comment that goes on from the line before: it comes from the
    /// state at the end of that line (DOC-16).
    pub(super) fn goes_on(&self) -> bool {
        self.doc.as_ref().is_some_and(|d| !d.first)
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

/// The state after the lines `src` of a code file from the state `at`, with no render: each line
/// of a comment opens, carries or closes its fence as its render does (D16-8, DOC-16).
pub(super) fn skimmed(src: &[(String, Mark)], at: &Parse) -> Parse {
    let Some(doc) = at.doc.clone() else { return at.clone() };
    let goes_on = Some(Arc::new(DocAt { first: false, ..(*doc).clone() }));
    src.iter().fold(at.clone(), |at, (line, _)| Parse { fence: fence_after(strip(line, doc.block), &at, &doc.lang), doc: goes_on.clone(), ..at })
}

/// The fence that is open after the text `text` of a line of a comment from the state `at`: a fence
/// line opens one, in the colors of the language that it names, else of the language of the file
/// `lang`, or closes the open one; a line of code carries the state of the highlight of the open
/// one on, as the render of the line does.
fn fence_after(text: &str, at: &Parse, lang: &str) -> Option<Arc<Fence>> {
    match (&at.fence, is_fence(text)) {
        (None, true) => Some(Arc::new(Fence::opened(&labeled(text, lang)))),
        (Some(_), true) | (None, false) => None,
        (Some(open), false) => Some(Arc::new(open.go_on(&[text.to_string()]).1)),
    }
}

/// The rows of the lines `src` of a comment of documentation at `width` from the state `at`, and
/// the state after them. Each line has its own rows; a row of code in a fence is code (NOTE-28).
pub(super) fn render(src: &[(String, Mark)], width: usize, at: Parse) -> (Inked, Parse) {
    let mut out = Inked { lines: Vec::new(), rows: Vec::new(), words: Vec::new(), starts: Vec::new(), code: Vec::new() };
    let mut at = at;
    for (i, (line, _)) in src.iter().enumerate() {
        let (rows, code, end) = line_rows(line, width, &at);
        out.rows.push(out.lines.len());
        out.starts.extend((0..rows.len()).map(|k| (k == 0).then_some((i, 0))));
        out.code.extend(code);
        out.lines.extend(rows);
        at = end;
    }
    // A code file has no words (DOC-8).
    out.words = vec![0; out.lines.len()];
    (out, at)
}

/// The rows of one line of a comment, whether each is code, and the state after it: the text of
/// the line rendered as a line of a note, at the width that the indent and the bar leave, each row
/// after them.
fn line_rows(line: &str, width: usize, at: &Parse) -> (Vec<Row>, Vec<bool>, Parse) {
    let doc = at.doc.clone().expect("a line of a comment of documentation");
    let indent = doc.indent.min(width / 2);
    let text = strip(line, doc.block);
    let md = Parse { front: false, skip_title: false, title_skipped: true, skip_blank: false, fence: at.fence.clone(), code: false, colors: true, doc: None };
    let inner = width.saturating_sub(indent + BAR.chars().count());
    let (r, _) = render_from(&[(text.to_string(), Mark::None)], inner, md, None, false);
    // A fence that names no language holds code in the language of the file, in its colors.
    let fence = fence_after(text, at, &doc.lang);
    let lead = piece(format!("{}{BAR}", " ".repeat(indent)), Ink::of(Hue::Dim).bg(Hue::Bg));
    let mut rows: Vec<Row> = r.lines.into_iter().map(|row| Row::of(std::iter::once(lead.clone()).chain(row.pieces()).collect()).filled(row.fill)).collect();
    let mut code = r.code;
    if rows.is_empty() {
        rows.push(Row::of(vec![lead]));
        code.push(false);
    }
    let goes_on = DocAt { first: false, ..(*doc).clone() };
    (rows, code, Parse { fence, doc: Some(Arc::new(goes_on)), ..at.clone() })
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
