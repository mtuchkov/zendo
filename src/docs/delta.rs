//! Delta: what changed in a note, drawn like `git-delta`: line numbers, full-width
//! red and green rows, and the changed words in a stronger color.

use crate::text::ink::{Hue, Ink, Piece, piece, width_of};
use crate::text::{ink, markdown};
use ratatui::style::Color;
use similar::{Algorithm, ChangeTag, TextDiff};
use std::cell;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tag {
    Same,
    Del,
    Add,
    /// A gap between hunks.
    Gap,
}

#[derive(Clone, Debug)]
pub struct Row {
    pub old: Option<usize>,
    pub new: Option<usize>,
    pub tag: Tag,
    /// Text parts; `true` marks the changed words.
    pub parts: Vec<(bool, String)>,
}

pub struct Delta {
    pub rows: Vec<Row>,
    pub added: usize,
    pub removed: usize,
}

impl Delta {
    pub fn is_empty(&self) -> bool {
        self.added == 0 && self.removed == 0
    }
}

thread_local! {
    /// The diffs that `compute` made on this thread.
    static COMPUTED: cell::Cell<usize> = const { cell::Cell::new(0) };
}

/// The diffs that `compute` made on this thread so far: a test sees that the loop of the UI makes
/// none (ASYNC-4). Only tests read it; the tests of `tests/` link the library with no `cfg(test)`.
#[doc(hidden)]
pub fn computed() -> usize {
    COMPUTED.get()
}

pub fn compute(old: &str, new: &str, context: usize) -> Delta {
    COMPUTED.set(COMPUTED.get() + 1);
    #[cfg(test)]
    markdown::rendered();
    let diff = TextDiff::configure()
        .algorithm(Algorithm::Patience)
        .diff_lines(old, new);
    let mut rows = Vec::new();
    let (mut added, mut removed) = (0, 0);
    for (i, group) in diff.grouped_ops(context).iter().enumerate() {
        if i > 0 {
            rows.push(Row {
                old: None,
                new: None,
                tag: Tag::Gap,
                parts: vec![],
            });
        }
        for op in group {
            for c in diff.iter_inline_changes(op) {
                let tag = match c.tag() {
                    ChangeTag::Equal => Tag::Same,
                    ChangeTag::Delete => {
                        removed += 1;
                        Tag::Del
                    }
                    ChangeTag::Insert => {
                        added += 1;
                        Tag::Add
                    }
                };
                let parts = c
                    .values()
                    .iter()
                    .map(|(emph, s)| (*emph, s.trim_end_matches(['\n', '\r']).to_string()))
                    .filter(|(_, s)| !s.is_empty())
                    .collect();
                rows.push(Row {
                    old: c.old_index().map(|i| i + 1),
                    new: c.new_index().map(|i| i + 1),
                    tag,
                    parts,
                });
            }
        }
    }
    Delta {
        rows,
        added,
        removed,
    }
}

fn rgb(c: Color) -> (f32, f32, f32) {
    match c {
        Color::Rgb(r, g, b) => (r as f32, g as f32, b as f32),
        _ => (0.0, 0.0, 0.0),
    }
}

/// Mix two theme colors: `t` = 0 gives `a`, 1 gives `b`.
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let (a, b) = (rgb(a), rgb(b));
    let m = |x: f32, y: f32| (x + (y - x) * t).round().clamp(0.0, 255.0) as u8;
    Color::Rgb(m(a.0, b.0), m(a.1, b.1), m(a.2, b.2))
}

/// The mix of the theme's background with the color of a removed line, of its changed words, of
/// an added line and of its changed words: the theme gives the slots `Hue::DelBg` and the others
/// these colors (WORK-5).
pub const DEL_BG: f32 = 0.20;
pub const DEL_EM: f32 = 0.42;
pub const ADD_BG: f32 = 0.18;
pub const ADD_EM: f32 = 0.40;

/// The rows of the delta at `width` columns, with no theme (MODEL-7): line numbers, full-width
/// rows of the removed and the added lines, and the changed words in a stronger color (WORK-5).
pub fn rows(d: &Delta, width: usize) -> Vec<ink::Row> {
    #[cfg(test)]
    markdown::rendered();
    let num_w = d
        .rows
        .iter()
        .filter_map(|r| r.new.or(r.old))
        .max()
        .unwrap_or(1)
        .to_string()
        .len()
        .max(3);
    let text_w = width.saturating_sub(num_w + 3).max(10);
    let mut out = Vec::new();
    for r in &d.rows {
        if r.tag == Tag::Gap {
            out.push(ink::Row::of(vec![piece(
                format!("{:>w$}  ⋯", "", w = num_w),
                Ink::of(Hue::Dim),
            )]));
            continue;
        }
        out.extend(line_rows(r, num_w, text_w + num_w + 3, width));
    }
    out
}

/// The rows of one line of the delta, wrapped to `wrap` columns and padded to `width`.
fn line_rows(r: &Row, num_w: usize, wrap: usize, width: usize) -> Vec<ink::Row> {
    let (sign, bg, em) = match r.tag {
        Tag::Del => ("-", Hue::DelBg, Hue::DelEm),
        Tag::Add => ("+", Hue::AddBg, Hue::AddEm),
        _ => (" ", Hue::None, Hue::None),
    };
    let base = Ink::of(Hue::Fg).bg(bg);
    let marked = bg != Hue::None;
    let parts = r
        .parts
        .iter()
        .map(|(emph, s)| {
            piece(
                s.clone(),
                if *emph && marked {
                    base.bg(em).bold()
                } else {
                    base
                },
            )
        })
        .collect();
    let no = r.new.or(r.old).map(|n| n.to_string()).unwrap_or_default();
    let (first, rest) = (
        format!("{no:>num_w$} {sign} "),
        format!("{:>num_w$} {sign} ", ""),
    );
    let gutter = Ink::of(if marked { Hue::Fg } else { Hue::Dim }).bg(bg);
    let row = |mut pieces: Vec<Piece>| {
        if let Some(g) = pieces.first_mut() {
            g.1.ink = gutter;
        }
        if marked {
            let used = width_of(&pieces);
            pieces.push(piece(
                " ".repeat(width.saturating_sub(used)),
                Ink::default().bg(bg),
            ));
        }
        ink::Row::of(pieces)
    };
    markdown::wrap_with(parts, wrap, &first, &rest)
        .into_iter()
        .map(row)
        .collect()
}

/// A unified diff as text, for prompts.
pub fn unified(old: &str, new: &str, label: &str) -> String {
    #[cfg(test)]
    markdown::rendered();
    TextDiff::from_lines(old, new)
        .unified_diff()
        .context_radius(2)
        .header(&format!("{label} (before)"), &format!("{label} (now)"))
        .to_string()
}

#[cfg(test)]
#[path = "delta_tests.rs"]
mod tests;
