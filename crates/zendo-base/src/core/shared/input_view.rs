//! The chat input as the screen draws it: plain data that the views of the chat input give
//! (VIEW-1, COMP-2), and that the agent group and the root pass on without the chat input.
use std::collections::BTreeMap;
use std::path::PathBuf;

/// The suggestions under the input show 4 at a time (CLAUDE-22): the composer pages them, and
/// the view of the root lays their rows.
pub const AT_ROWS: usize = 4;

/// The text of the input as it shows in its box.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InputView {
    /// Each line that has a row that shows, by its index: the chips are found in the whole line.
    pub lines: BTreeMap<usize, String>,
    /// The rows that show, from the top of the box: the line of each, and its chars `start..end`.
    pub rows: Vec<(usize, usize, usize)>,
    /// The place of the cursor: its row in `rows`, and its column in cells.
    pub cursor: (usize, usize),
    /// The chip in focus: its line, and its chars `start..end` in it.
    pub hot: Option<(usize, usize, usize)>,
    /// The selection: its start and its end, each a line and a char in it, start before end. The
    /// default question of an action is one (CLAUDE-86).
    pub selection: Option<((usize, usize), (usize, usize))>,
    /// The labels of the chips whose file is gone (CLAUDE-57).
    pub gone: Vec<String>,
}

/// The page of the suggestions under the input that shows: the hits of the page, the index of the
/// selected one and of the first one of the page among all hits, and the count of all hits.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Picks {
    /// The files of `@query`, or only the templates (CLAUDE-22, CLAUDE-62).
    At {
        query: String,
        templates: bool,
        hits: Vec<PathBuf>,
        sel: usize,
        first: usize,
        total: usize,
    },
    /// The slash commands that match: the name and the description of each (ADR 0027).
    Slash {
        hits: Vec<(String, String)>,
        sel: usize,
        first: usize,
        total: usize,
    },
}

/// What the chip window shows above its text (CLAUDE-48, CLAUDE-49): the label of the chip, its
/// style (0 a text or a file, 1 text from the chat, 2 an error), and the width of its widest line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChipHead {
    pub label: String,
    pub style: usize,
    pub widest: usize,
}
