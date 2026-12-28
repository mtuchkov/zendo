//! The comments of documentation of a code file in read mode (FILES-119, FILES-125): a comment is
//! one block of the code file (DOC-8). Its lines lose their comment marks, and the text renders as
//! the markdown of a note at the indent of the comment, with a bar in the dim color at its left:
//! the lines of a paragraph join and wrap, and a block of code, fenced or indented by four spaces,
//! keeps its lines in the colors of the language of the file (ADR 0039); the markdown of the
//! lines is in `doc_markdown.rs`. The row of each source line is the first row of what it renders
//! in, so a line that starts a row shows its number (FILES-121).
use super::fence::{Fence, info_of};
use super::logicals::render_logicals;
use super::split::Parse;
use super::{
    FILE_FENCE, Hue, Ink, Inked, Logical, Mark, Opener, Renderer, Row, code_pieces, join, piece,
};
use crate::text::rejoin::Cont;
use md::{Md, markdown};
use std::iter;
use std::sync::Arc;

#[path = "doc_markdown.rs"]
mod md;

/// The bar at the left of a rendered comment, after its indent: no char of the text (NOTE-28).
pub const BAR: &str = "│ ";

/// The words of the info of a fence of rustdoc that name no language: its code is in the language
/// of the file.
const NO_LANGUAGE: [&str; 7] = [
    "rust",
    "ignore",
    "no_run",
    "should_panic",
    "compile_fail",
    "test_harness",
    "standalone_crate",
];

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
        Parse {
            doc: Some(Arc::new(DocAt {
                indent,
                lang: lang.to_string(),
                block,
            })),
            ..Parse::code_file()
        }
    }

    /// The state is of a comment of documentation.
    pub fn is_doc(&self) -> bool {
        self.doc.is_some()
    }

    /// The state after a block of a code file from this state: a line of code keeps it, and a
    /// comment ends in the state of code, as each line of code starts (DOC-16).
    pub(super) fn after_code(&self) -> Parse {
        if self.is_doc() {
            Parse::code_file()
        } else {
            self.clone()
        }
    }
}

/// The text of the comment line `line` with no comment marks: `*/` at its end; `///`, `//!`, `/**`,
/// `/*!`, `//` or `/*` at its start, the marks of the C family of languages; in a block comment,
/// a lone `*` that starts a line, before a space or the end; and the space after the mark
/// (FILES-119).
pub fn strip(line: &str, block: bool) -> &str {
    let t = line.trim();
    let t = t.strip_suffix("*/").map_or(t, str::trim_end);
    let opened = ["///", "//!", "/**", "/*!", "//", "/*"]
        .iter()
        .find_map(|m| t.strip_prefix(m));
    let star = || {
        t.strip_prefix('*')
            .filter(|rest| block && (rest.is_empty() || rest.starts_with(' ')))
    };
    let body = opened.or_else(star).unwrap_or(t);
    body.strip_prefix(' ').unwrap_or(body)
}

/// The mark that opens the comment of documentation that the line `line` starts: `///`, `//!`,
/// `/**` or `/*!`; none for a line that goes on with a block comment. A comment ends where the
/// kind of its mark changes: each kind documents another thing (FILES-119).
pub(super) fn opener(line: &str) -> Option<&'static str> {
    let t = line.trim_start();
    ["///", "//!", "/**", "/*!"]
        .into_iter()
        .find(|m| t.starts_with(m))
}

/// The rows of the lines `src` of a comment of documentation at `width` from the state `at` of its
/// start, and the state after it, of code: its text renders as a note, at the width that the
/// indent and the bar leave, each row after them; a row of code is code (NOTE-28).
pub(super) fn render(src: &[(String, Mark)], width: usize, at: Parse) -> (Inked, Parse) {
    let doc = at.doc.clone().expect("a comment of documentation");
    let md = markdown(src, doc.block);
    let indent = doc.indent.min(width / 2);
    let inner = width.saturating_sub(indent + BAR.chars().count()).max(10);
    let mut out = Inked {
        lines: Vec::new(),
        rows: Vec::new(),
        words: Vec::new(),
        starts: Vec::new(),
        code: Vec::new(),
    };
    // The runs of prose and of indented code render each alone: a run of code starts after a blank
    // line or at the start, and the blank lines after it are prose, so no paragraph, fence or
    // table goes across the end of a run.
    for part in md.chunk_by(|a, b| a.code == b.code) {
        let r = if part[0].code {
            code_rows(part, inner, &doc.lang)
        } else {
            prose(part, inner, &doc.lang)
        };
        let base = out.lines.len();
        out.rows.extend(r.rows.iter().map(|row| row + base));
        out.starts.extend(
            r.starts
                .into_iter()
                .map(|s| s.and_then(|(t, ch)| part.get(t).map(|l| (l.line, ch + l.skip)))),
        );
        out.code.extend(r.code);
        out.lines.extend(r.lines);
    }
    (framed(out, src.len(), &md, indent), Parse::code_file())
}

/// The rows of the prose `part` of a comment at `width`, as a note renders them; a fence that names
/// no language holds code in the language of the file `lang`, in its colors (ADR 0039).
fn prose(part: &[Md], width: usize, lang: &str) -> Inked {
    let text: Vec<(String, Mark)> = part.iter().map(|l| (l.text.clone(), Mark::None)).collect();
    let logicals = join(&text, false, None);
    // Each line that opens a fence names its language; a line that closes one stays (NOTE-54).
    let mut open = None;
    let heads: Vec<Logical> = logicals
        .iter()
        .map(|l| {
            let opens = open.is_none() && !l.verbatim;
            open = if l.verbatim {
                open
            } else {
                Opener::after(open, &l.text)
            };
            Logical {
                text: match open.filter(|_| opens) {
                    Some(o) => labeled(o, &l.text, lang),
                    None => l.text.clone(),
                },
                ..*l
            }
        })
        .collect();
    let (code, _) = code_pieces(&heads, None);
    let note = Parse {
        front: false,
        skip_title: false,
        title_skipped: true,
        skip_blank: false,
        fence: None,
        code: false,
        colors: true,
        doc: None,
    };
    render_logicals(&logicals, &text, width, &note, (None, true), code).0
}

/// The rows of the indented block of code `part` of a comment at `width`, as the rows of a fence
/// in the language of the file `lang`: a line of it that looks like a fence is code too (FILES-125).
fn code_rows(part: &[Md], width: usize, lang: &str) -> Inked {
    let lines: Vec<String> = part.iter().map(|l| l.text.clone()).collect();
    let (kinds, _) = Fence::opened(&labeled(Opener::ticks(), "```", lang)).go_on(&lines);
    let code = kinds
        .map(|rows| rows.into_iter().enumerate().collect())
        .unwrap_or_default();
    let mut r = Renderer {
        width,
        skip_title: false,
        out: Vec::new(),
        fence: Some(Opener::ticks()),
        title_skipped: true,
        skip_blank: false,
        code,
        code_rows: Vec::new(),
        front_rows: Vec::new(),
    };
    let rows: Vec<usize> = lines
        .iter()
        .enumerate()
        .map(|(i, l)| (r.out.len(), r.code_line(i, l, Mark::None)).0)
        .collect();
    let starts = r
        .code_rows
        .iter()
        .map(|&(row, ch)| Some((rows.partition_point(|x| *x <= row).saturating_sub(1), ch)))
        .collect();
    Inked {
        code: vec![true; r.out.len()],
        words: vec![0; r.out.len()],
        lines: r.out,
        rows,
        starts,
    }
}

/// The rows `r` of the markdown `md` of a comment of `n` lines as the rows of the comment: each row
/// after the indent `indent` and the bar, the row of each line of the comment, and no words
/// (DOC-8). A first or a last line that the markdown has not, of only marks, is on the row of the
/// line next to it (FILES-121).
fn framed(r: Inked, n: usize, md: &[Md], indent: usize) -> Inked {
    let first = md.first().map_or(0, |l| l.line);
    let rows = (0..n)
        .map(|i| {
            r.rows
                .get(i.clamp(first, first + md.len().max(1) - 1) - first)
                .copied()
                .unwrap_or(0)
        })
        .collect();
    let lead = piece(
        format!("{}{BAR}", " ".repeat(indent)),
        Ink::of(Hue::Dim).bg(Hue::Bg),
    );
    // A row that the wrap continued keeps its mark, past the chars of the frame (PANES-70).
    let bar = lead.0.chars().count();
    let framed = |row: Row| Row {
        cont: row.cont.map(|c| Cont {
            above: c.above + bar,
            lead: c.lead + bar,
            ..c
        }),
        ..Row::of(iter::once(lead.clone()).chain(row.pieces()).collect()).filled(row.fill)
    };
    let mut lines: Vec<Row> = r.lines.into_iter().map(framed).collect();
    let (starts, code) = if lines.is_empty() {
        lines.push(Row::of(vec![lead]));
        (vec![Some((0, 0))], vec![false])
    } else {
        (r.starts, r.code)
    };
    Inked {
        words: vec![0; lines.len()],
        lines,
        rows,
        starts,
        code,
    }
}

/// The head `text` of the fence `opener` with the language that its code is in, as the fence of a
/// whole file, where every language is on: the one that it names, else `lang`.
fn labeled(opener: Opener, text: &str, lang: &str) -> String {
    let word = info_of(text).split([',', ' ']).next().unwrap_or("").trim();
    let named = !word.is_empty() && !NO_LANGUAGE.contains(&word) && !word.starts_with("edition");
    format!(
        "{}{} {FILE_FENCE}",
        opener.marks(),
        if named { word } else { lang }
    )
}

#[cfg(test)]
#[path = "doc_comment_tests.rs"]
mod tests;
