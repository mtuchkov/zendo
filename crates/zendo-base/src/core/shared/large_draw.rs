//! What the screen draws of the read view of a large document: the rows of its lines, the line of
//! its cursor and, in write mode, the column of the caret. The large documents give it as plain
//! data (VIEW-1); the screen reads no model of them (COMP-2, DOC-34).
/// A line of the view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Row {
    /// The line, without its terminator; in a `Draw`, as far as the screen can show it.
    Text(String),
    /// The start of a line that is longer than its window; in a `Draw`, as far as the screen can
    /// show it.
    Cut(String),
    /// No window holds the line yet: its read waits or is still to ask.
    Loading,
    /// No window holds the line, and the last scan or read failed: `Draw::failed` tells why
    /// (A6W-24).
    Failed,
}

/// The rows of the view from its top, and what the screen needs to draw them; no rows while no
/// view shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Draw {
    /// A row for each line of the view that the document has.
    pub rows: Vec<Row>,
    /// The place in `rows` of the line of the cursor, when the screen shows it.
    pub cursor: Option<usize>,
    /// The words of the last failure of the document, none while it has none.
    pub failed: String,
    /// The char of the caret while write mode is on: in `around` when the line of the cursor is
    /// text, else in that line.
    pub caret: Option<usize>,
    /// The text of the line of the cursor round the caret, while write mode is on and the line
    /// is text: the screen draws the caret line from it.
    pub around: String,
}
