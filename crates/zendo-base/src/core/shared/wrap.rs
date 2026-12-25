//! The wrap and the visible part of a document that a command opens (DOC-8, DOC-9).

use crate::text::code;
use std::path::Path;

/// The wrap of a document that opens: the column of prose, or the code pane `columns` wide with
/// the code width `width`, whose gutter needs the number of lines of the text (DOC-8, DOC-9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wrap {
    Prose(usize),
    Code { columns: u16, width: u16 },
}

/// The part of a document that its open renders (DOC-9): the screen of `height` rows and the
/// `margin` rows after it (DOC-10), around the source line `line` where the open goes, the top
/// for 0, with `lead` rows of the screen above it. The core gives the margin, so that the runtime
/// renders it with no call into the core (CORE-3).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Visible {
    pub line: usize,
    pub lead: usize,
    pub height: usize,
    pub margin: usize,
}

impl Wrap {
    /// The width of the text of `text` in the read view: the column of prose, or the code column
    /// of the pane, whose gutter needs the number of the lines of the text.
    pub fn width(self, text: &str) -> usize {
        match self {
            Wrap::Prose(width) => width,
            Wrap::Code { columns, width } => code_width(columns, width, text.lines().count()),
        }
    }

    pub fn code(self) -> bool {
        matches!(self, Wrap::Code { .. })
    }
}

/// The text of the document `path` wraps as prose: it is no code file, whose lines only wrap at the
/// width of the pane (TEXT-15, DOC-8).
pub fn prose(path: &Path) -> bool {
    !code::is_code(path)
}

/// The width of the text of a code file of `lines` lines in a pane `columns` wide with the code
/// width `width`: the column of the code and its gutter, as wide as the code and the gutter and
/// at most the pane but 4, at least 10, without the gutter, at most a quarter of the column.
fn code_width(columns: u16, width: u16, lines: usize) -> usize {
    let gutter = code::gutter(lines);
    let column = width
        .saturating_add(gutter)
        .min(columns.saturating_sub(4))
        .max(10);
    usize::from(column - gutter.min(column / 4))
}

#[cfg(test)]
#[path = "wrap_tests.rs"]
mod tests;
