//! The plain data of the base window of the worktree changed view that the screen draws
//! (FILES-92 to FILES-95, FILES-99): what the window does now, and what it shows, its field as plain
//! text. The window of the docs group decides; no model lives here.
use std::path::PathBuf;

/// What the window does now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stage {
    /// The user types and picks.
    Pick,
    /// Git checks this name, or fetches it from `origin`.
    Wait { name: String, fetch: bool },
    /// The name is no branch here: fetch it from `origin`? (FILES-94)
    Ask(String),
    /// What went wrong; the base stays (FILES-95, FILES-99).
    Failed(String),
}

/// What the open window shows: the checkout, the field, the branches that match it, the selection
/// and what the window does now (FILES-92).
#[derive(Clone, Debug)]
pub struct BaseView {
    /// The checkout whose base the window sets, from the repo root.
    pub dir: PathBuf,
    /// The text of the field.
    pub text: String,
    /// The selection in the field, in chars, end exclusive.
    pub selection: Option<(usize, usize)>,
    /// The width of the text before the cursor of the field, in cells.
    pub cursor_width: usize,
    /// The branches that match the text of the field.
    pub rows: Vec<String>,
    /// Git still reads the branches.
    pub loading: bool,
    /// Why the branches did not come (FILES-95).
    pub note: Option<String>,
    pub selected: usize,
    pub stage: Stage,
}
