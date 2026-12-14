//! The find panel as a component of the docs group (COMP-1, COMP-4; find.md, find-modes.md,
//! find-regex.md): it opens and closes, steps through its modes and rows, asks the worker for the
//! query (ADR 0017), reads the titles of the files and the file of its preview, and makes its lists
//! from the library that the root gives it; the root gives back the screen that the panel stood
//! over (COMP-7).
use crate::core::shared::Latest;
use crate::docs::grep::{self, Hit};
use crate::docs::notes::Note;
use std::path::{Path, PathBuf};

mod cmd;
mod list;
mod mode;
mod moves;
mod msg;
mod pages;
mod query;
mod rank;
mod symbols;
mod view;

pub use cmd::{Cmd, WorkerCmd};
pub use mode::FindMode;
pub use msg::{Msg, News, Out};
#[cfg(test)]
use query::default_ids;
pub use symbols::Symbols;
pub use view::View;

/// One row of the find panel.
#[derive(Clone, Debug)]
pub struct FindItem {
    pub path: PathBuf,
    pub title: String,
    /// When the user opened it, for a recent file.
    pub at: Option<chrono::DateTime<chrono::Local>>,
    /// The lines with a match in the text: the first one is where `enter` opens the file.
    pub snippets: Vec<grep::Snippet>,
    /// The byte ranges of the match in the path that the row shows, in dir (FIND-68).
    pub path_hits: Vec<(usize, usize)>,
}

#[derive(Default)]
pub struct Find {
    query: crate::text::field::Field,
    items: Vec<FindItem>,
    sel: usize,
    /// The file of the selected row, read for the preview; the last one shows while the next
    /// one comes.
    preview: Latest<Option<Note>>,
    /// The blocks of the body of the preview, with the rows around the match rendered: the view
    /// styles its window from them and renders no file (BUDGET-1).
    rows: Option<Box<crate::text::markdown::Kept>>,
    /// The file and the source line of the match whose preview the model asked for last.
    previewed: Option<(PathBuf, usize)>,
    /// The width and the height of the preview on the screen; none before the first fit.
    size: Option<(usize, usize)>,
    /// The file that zendo saw last in the note pane.
    seen: Option<PathBuf>,
    mode: FindMode,
    /// `[.*]`: the query is a regular expression (FIND-44); it stays from one open to the next.
    regex: bool,
    /// The regular expression does not compile (FIND-46).
    bad_regex: bool,
    /// The search in the text of the query runs (FIND-43).
    running: bool,
    /// The number of rows of each mode, in the order of `FindMode::ALL`.
    counts: [usize; 4],
    /// A limit of rank left out matches of each mode, in the order of `FindMode::ALL` (FIND-63).
    cut: [bool; 4],
    /// The order of the list: of the settings at each open, until the user switches it (FIND-60).
    order: crate::docs::find_rules::Order,
    /// The user switched the order in this open: the rules of its walk keep it.
    switched: bool,
    /// The files whose path matches in the pages of dir that came (FIND-74).
    dir_paths: Vec<PathBuf>,
    /// The search of dir reached the end of the files; None before its first page (FIND-65).
    end: Option<bool>,
    /// The place in the order of dir where the last page that came ended: the next page starts
    /// there (FIND-74).
    place: usize,
    /// The page that the user asked for, after the last row of the list then (none: no row): its
    /// first row is selected when it comes (FIND-66, FIND-76).
    page_after: Option<Option<PathBuf>>,
    /// The number of the last `more` of dir: a mode change stops the older ones (FIND-75).
    fill: u64,
    /// The file of the last row of the mode in view, also of a row that waits for its title.
    last: Option<PathBuf>,
    /// The marks of a match in a line, for the preview.
    mark: Option<regex::Regex>,
    /// The files of the repository, walked when the panel opened (FIND-39); None until they come.
    files: Option<Vec<PathBuf>>,
    /// The roots of the walk of this open and the notes folders (FIND-18, FIND-56).
    roots: (Vec<PathBuf>, Vec<PathBuf>),
    /// The query that the list shows: the last valid one (FIND-46).
    searched: rank::Searched,
    /// The matches of rank of that query (FIND-61).
    ranked: rank::Ranked,
    /// The rules of `[find]`: of the start, then of the walk of the last open (FIND-51 to FIND-57).
    rules: crate::docs::find_rules::FindRules,
    /// The number of this open of the panel: the answers of the walk of another open do not count.
    opened: u64,
    /// Which files are code, as the walk read the syntaxes (FIND-50).
    code: crate::text::code_kinds::CodeKinds,
    /// The matches in the text of the query.
    hits: Vec<Hit>,
    /// The number of the query; the worker drops older ones (FIND-40).
    seq: u64,
    /// The forms of a requirement ID: the tag patterns (FIND-34).
    id_patterns: Vec<regex::Regex>,
    /// Titles and the text test of files, read once while the panel is open.
    meta: std::collections::HashMap<PathBuf, (String, bool)>,
    /// The files of the list whose title the model asked for.
    asked: std::collections::BTreeSet<PathBuf>,
    /// The Symbols tab, while the panel that code opened is open (NAV-29, NAV-30).
    symbols: Option<Symbols>,
    /// The panel is open: the answers of the worker and the titles change the list only then.
    open: bool,
}

impl Find {
    pub fn query(&self) -> &crate::text::field::Field {
        &self.query
    }

    pub fn items(&self) -> &[FindItem] {
        &self.items
    }

    pub fn sel(&self) -> usize {
        self.sel
    }

    pub fn mode(&self) -> FindMode {
        self.mode
    }

    /// `[.*]` is on; the regular expression does not compile; the search runs.
    pub fn regex(&self) -> bool {
        self.regex
    }

    pub fn bad_regex(&self) -> bool {
        self.bad_regex
    }

    pub fn running(&self) -> bool {
        self.running
    }

    pub fn counts(&self) -> [usize; 4] {
        self.counts
    }

    /// The order of the list (FIND-59).
    pub fn order(&self) -> crate::docs::find_rules::Order {
        self.order
    }

    /// The files of the repository, when the walk told them (FIND-39).
    pub fn files(&self) -> Option<&[PathBuf]> {
        self.files.as_deref()
    }

    /// Which files are code, as the last walk read the syntaxes.
    pub fn code(&self) -> &crate::text::code_kinds::CodeKinds {
        &self.code
    }

    /// The rules of `[find]`: of the start, then of the walk of the last open.
    pub fn rules(&self) -> &crate::docs::find_rules::FindRules {
        &self.rules
    }

    /// The files with matches in the text that the search told.
    pub fn text_hits(&self) -> &[Hit] {
        &self.hits
    }

    /// The title of the file `path` and whether it is text, when the runtime read them.
    pub fn meta_of(&self, path: &Path) -> Option<&(String, bool)> {
        self.meta.get(path)
    }

    /// The files whose title the model asked the runtime for while the panel is open.
    pub fn asked(&self) -> &std::collections::BTreeSet<PathBuf> {
        &self.asked
    }

    pub fn mark(&self) -> Option<&regex::Regex> {
        self.mark.as_ref()
    }

    /// The panel opens or closes: the titles are read again the next time.
    fn forget_meta(&mut self) {
        self.meta.clear();
        self.asked.clear();
    }

    /// The number of the query whose search runs.
    pub(crate) fn searching(&self) -> Option<u64> {
        self.running.then_some(self.seq)
    }

    /// The file of the preview.
    pub fn preview(&self) -> Option<&Note> {
        self.preview.value().as_ref()
    }

    /// The blocks of the preview, and the source line that they were rendered around.
    pub fn preview_rows(&self) -> Option<(&crate::text::markdown::Kept, usize)> {
        self.rows
            .as_deref()
            .zip(self.previewed.as_ref().map(|(_, line)| *line))
    }

    /// The size of the preview on the screen that the panel knows.
    pub(crate) fn preview_size(&self) -> Option<(usize, usize)> {
        self.size
    }

    /// The walk of the files of an open panel has not ended.
    pub(crate) fn walking(&self, open: bool) -> bool {
        open && self.files.is_none()
    }
}

#[cfg(test)]
#[path = "find_tests.rs"]
mod tests;
