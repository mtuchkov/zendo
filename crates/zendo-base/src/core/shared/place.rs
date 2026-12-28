//! A place in the open document where the reader goes when the document shows (DOC-4, LINK-10,
//! INTER-15, NAV-2).

/// A place in the open document for the reader.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    /// A row of the screen text.
    Row(usize),
    /// A line of the source.
    Line(usize),
    /// The line of a step, with the output that the step kept: past the end of the file, the
    /// chip window shows it (INTER-15).
    Step {
        line: usize,
        output: Option<StepOutput>,
    },
    /// A line of the source that a link names (LINK-10).
    LinkLine(usize),
    /// The line and the char, from 0, of a name that code navigation found (NAV-2).
    Name { line: usize, column: usize },
    /// A place of the screen, and the place of the cursor in the text (DOC-4): the first rows of
    /// a known width put the cursor on it; with the other end of a selection (TABS-25).
    At {
        scroll: usize,
        row: usize,
        col: usize,
        text: Option<(usize, usize)>,
        anchor: Option<(usize, usize)>,
    },
}

/// The output that a step kept, with the title of the step (ACT-16, INTER-15).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StepOutput {
    pub title: String,
    pub lines: Vec<String>,
}
