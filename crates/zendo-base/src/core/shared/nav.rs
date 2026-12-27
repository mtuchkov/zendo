//! The plain data that the root and the code group exchange about code navigation (NAV-7, NAV-11,
//! NAV-28): where the user is, a name on the screen, the name under the cursor, which the root
//! measures from its panes and the code group compares, and the hover and the marks of the
//! occurrences, which the screen draws (VIEW-1). The root names no child of the code group
//! (COMP-2).
use crate::core::shared::Focus;
use crate::text::ink::Row;
use std::path::PathBuf;

/// Where the user is and what takes the keys: the agent session, the document on the screen,
/// write mode or read mode of the note pane, the float of a new note, the pane in focus, and in
/// write mode the version of the text. A hover, and a request of navigation that waits, count only
/// while it stays (NAV-7, NAV-14).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spot {
    pub session: usize,
    pub doc: Option<PathBuf>,
    /// The note pane is in write mode.
    pub writes: bool,
    pub float: bool,
    /// The find panel is open: a place that comes would open under it (NAV-7).
    pub find: bool,
    pub focus: Focus,
    /// The version of the text of the editor in write mode: an edit ends the request, whose place
    /// counts in the text before it.
    pub version: Option<u64>,
}

/// A name on the screen: its source line, its chars `from..to` in the line, and where it starts on
/// the screen: the row of the rows of the mode, and the cell of the text column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Name {
    pub line: usize,
    pub from: usize,
    pub to: usize,
    pub row: usize,
    pub x: u16,
}

/// Where the user is: the place of code navigation, the scroll and the width of the text. A
/// change moves the names on the screen, so the hover goes (NAV-14).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Here {
    pub spot: Spot,
    pub scroll: usize,
    pub width: usize,
}

/// The hover that shows, as the screen draws it, under or over its name: where its name starts on
/// the screen, the row of the rows of the mode and the cell of the text column; its rows, the cells
/// of its widest row, and the first row that shows (NAV-11, NAV-13).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shown {
    pub row: usize,
    pub x: u16,
    pub rows: Vec<Row>,
    pub width: usize,
    pub scroll: usize,
}

/// A name under the cursor: the document and the version of its text, the source line and the
/// chars `from..to` of the name in it (NAV-28).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct At {
    pub doc: PathBuf,
    pub version: u64,
    pub line: usize,
    pub from: usize,
    pub to: usize,
}

/// An occurrence that shows: its source line, the chars `from..to` of the name in it, and whether
/// the name is written there, as `x = 1`: a write has the selection color, a read or a use that the
/// server does not tell the dim one (NAV-28).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mark {
    pub line: usize,
    pub from: usize,
    pub to: usize,
    pub writes: bool,
}

/// What the screen draws of the hover (NAV-11, NAV-13, VIEW-1): the hover that shows, if one does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HoverView<'a> {
    pub shown: Option<&'a Shown>,
}

/// What the screen draws of the occurrences in the text of the note pane (NAV-28, NAV-31, VIEW-1):
/// the marks of the name under the cursor, none in another text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OccView<'a> {
    pub marks: &'a [Mark],
}
