//! The wrap and the visible part of a document that a command opens (DOC-8, DOC-9).

/// The wrap of a document that opens: the column of prose, or the code pane `columns` wide with
/// the code width `width`, whose gutter needs the number of lines of the text (DOC-8, DOC-9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wrap {
    Prose(usize),
    Code { columns: u16, width: u16 },
}

/// The part of a document that its open renders (DOC-9): the screen of `height` rows and the
/// margin, around the source line `line` where the open goes, the top for 0, with `lead` rows of
/// the screen above it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Visible {
    pub line: usize,
    pub lead: usize,
    pub height: usize,
}

impl Wrap {
    /// The width of the text of `text` in the read view.
    pub fn width(self, text: &str) -> usize {
        match self {
            Wrap::Prose(width) => width,
            Wrap::Code { columns, width } => usize::from(crate::core::ui::code_column(ratatui::layout::Rect::new(0, 0, columns, 1), width, text.lines().count()).1.width),
        }
    }

    pub fn code(self) -> bool {
        matches!(self, Wrap::Code { .. })
    }
}
