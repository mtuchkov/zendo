//! What the screen draws of the read view of a large document: the rows of its lines, the line of
//! its cursor and, in write mode, the column of the caret. The large documents give it as plain
//! data (VIEW-1); the screen reads no model of them (COMP-2, DOC-34).
use std::borrow::Cow;

/// A line of the view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Row<'a> {
    /// The whole line, without its terminator.
    Text(Cow<'a, str>),
    /// The start of a line that is longer than its window.
    Cut(Cow<'a, str>),
    /// No window holds the line yet: its read waits or is still to ask.
    Loading,
    /// No window holds the line, and the last scan or read failed: `Draw::failed` tells why
    /// (A6W-24).
    Failed,
}

/// The rows of the view from its top, and what the screen needs to draw them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draw<'a> {
    /// A row for each line of the view that the document has.
    pub rows: Vec<Row<'a>>,
    /// The place in `rows` of the line of the cursor, when the screen shows it.
    pub cursor: Option<usize>,
    /// The words of the last failure of the document, none while it has none.
    pub failed: &'a str,
    /// The char of the cursor in its line while write mode is on.
    pub caret: Option<usize>,
}
