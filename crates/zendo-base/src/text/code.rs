//! A file that is not markdown shows as code: its lines wrapped at the column, in the colors of its
//! language, with line numbers. Read mode and write mode show it the same way. This file holds
//! the rows with no theme (MODEL-7); the child `themed` styles them.
mod themed;
pub use themed::render;

use crate::text::editor::{TAB_WIDTH, wrap_line};
use crate::text::highlight::{self, Kind};
use crate::text::ink::{Hue, Ink, Piece, Row, Tone};
use crate::text::markdown;
use crate::text::markdown::Inked;
use crate::text::rejoin::Cont;
use std::path::Path;

/// The text column of a code file, in chars, without the line numbers.
pub const CODE_WIDTH: u16 = 120;

/// A file shows as code when it is not markdown.
pub fn is_code(p: &Path) -> bool {
    p.extension().is_none_or(|e| e != "md")
}

/// The language of a file for the highlighter: its extension, or its name when it has none.
pub fn lang_of(p: &Path) -> String {
    p.extension()
        .or_else(|| p.file_name())
        .map(|e| e.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The width of the line numbers of a file of `n` lines: the digits and one space.
pub fn gutter(n: usize) -> u16 {
    n.max(1).to_string().len() as u16 + 1
}

/// The rows of a file with no theme (MODEL-7): each line wrapped at `width`, in pieces of a kind.
/// `rows` has the first row of each line, and `starts` the line and the char where each row
/// starts.
pub fn inked(lines: &[String], lang: &str, width: usize) -> Inked {
    rows(lines, highlight::file_pieces(lang, lines).as_ref(), width)
}

/// The rows of the lines `lines` with their pieces of a kind `pieces`, as `render` makes them: a
/// part of a file renders as in the whole file with the pieces that the whole file gives it.
pub fn rows(lines: &[String], pieces: Option<&highlight::Rows>, width: usize) -> Inked {
    markdown::rendered();
    let mut out = Inked {
        lines: Vec::new(),
        rows: Vec::new(),
        words: Vec::new(),
        starts: Vec::new(),
        code: Vec::new(),
    };
    for (i, line) in lines.iter().enumerate() {
        out.rows.push(out.lines.len());
        let chars: Vec<char> = line.chars().collect();
        let kinds = kinds_of(pieces.and_then(|p| p.get(i)), chars.len());
        // A row after the first one of a line goes on with the next char of the line: its rows
        // hold all of its chars, the spaces of a break too, and a tab as the spaces that show it
        // (PANES-70).
        let mut above = None;
        for (a, b) in wrap_line(line, width) {
            out.starts.push(Some((i, a)));
            let row = Row::of(spans(&chars[a..b], &kinds[a..b]));
            let shown = row.text.chars().count();
            out.lines.push(Row {
                cont: above.map(|above| Cont {
                    above,
                    lead: 0,
                    space: false,
                }),
                ..row
            });
            above = Some(shown);
        }
    }
    out.words = vec![0; out.lines.len()];
    out.code = vec![true; out.lines.len()];
    out
}

/// The kind of each char of a line; plain when the pieces do not fit the line.
fn kinds_of(pieces: Option<&Vec<(Kind, String)>>, n: usize) -> Vec<Kind> {
    let kinds: Vec<Kind> = pieces
        .into_iter()
        .flatten()
        .flat_map(|(k, s)| s.chars().map(move |_| *k))
        .collect();
    if kinds.len() == n {
        kinds
    } else {
        vec![Kind::Plain; n]
    }
}

/// One piece for each run of chars of one kind. A tab shows as spaces.
fn spans(chars: &[char], kinds: &[Kind]) -> Vec<Piece> {
    let mut out: Vec<(Kind, String)> = Vec::new();
    for (c, k) in chars.iter().zip(kinds) {
        let text = if *c == '\t' {
            " ".repeat(TAB_WIDTH)
        } else {
            c.to_string()
        };
        match out.last_mut() {
            Some((lk, s)) if lk == k => s.push_str(&text),
            _ => out.push((*k, text)),
        }
    }
    out.into_iter()
        .map(|(kind, s)| {
            (
                s,
                Tone {
                    ink: Ink::of(Hue::Fg),
                    kind,
                },
            )
        })
        .collect()
}

#[cfg(test)]
#[path = "code_tests.rs"]
mod tests;
