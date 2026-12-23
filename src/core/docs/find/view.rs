//! What the screen draws of the find panel (VIEW-1; find.md, find-modes.md, find-preview.md,
//! code-search.md): the tabs of its modes with their counts, the query line, the rows with their
//! matches, the selection, the preview, and the Symbols tab, as plain data. The root draws only
//! from it and decides nothing from it: each decision is a message of the panel (COMP-3).
use super::{Find, FindMode};
use crate::core::shared::find_rules;
use crate::core::shared::lsp::client::Symbol;
use crate::core::shared::note::Note;
use crate::text::field::Field;
use crate::text::markdown::Kept;
use std::path::Path;

/// The view of the find panel: plain data for the screen.
#[derive(Clone, Debug)]
pub struct View<'a> {
    /// The tabs of the modes, left to right: the name, what follows it (the count, `+` where a
    /// limit cut matches, `…` while it waits), and whether it is the mode in view (FIND-21,
    /// FIND-63, NAV-30).
    pub modes: Vec<(&'static str, String, bool)>,
    /// The mode in view.
    pub mode: FindMode,
    /// The Symbols tab is the mode in view: its rows are the places of a search of code (NAV-29).
    pub symbols: bool,
    /// Notes is the mode in view: `?` asks the agent about all notes (FIND-41).
    pub notes: bool,
    /// The query line, and its buttons: `[.*]`, whether its expression compiles, and the name of
    /// the order (FIND-44, FIND-46, FIND-59).
    pub query: &'a Field,
    pub regex: bool,
    pub bad_regex: bool,
    pub order: &'static str,
    /// The order is rank: the row that searches more switches to dir (FIND-63).
    pub rank: bool,
    /// The rows of the mode in view, and the selected one.
    pub rows: Vec<Row<'a>>,
    pub sel: usize,
    /// The last row searches more, and whether it is selected (FIND-63, FIND-65).
    pub more: Option<bool>,
    /// The marks of a match in a line of the preview.
    pub mark: Option<&'a regex::Regex>,
    /// The preview of the selected row, when its file came (FIND-3).
    pub preview: Option<Preview<'a>>,
    /// The Symbols tab, while the panel that code opened is open (NAV-29, NAV-30).
    pub tab: Option<Tab<'a>>,
    /// The walk of the files of the open panel has not ended (FIND-39).
    pub walking: bool,
    /// The number of the query whose search runs (FIND-43).
    pub searching: Option<u64>,
}

/// A row of the list: the title of the file, its path with the match in it, when the user opened
/// it, and the lines of its matches (FIND-2, FIND-68).
#[derive(Clone, Debug)]
pub struct Row<'a> {
    pub title: &'a str,
    pub path: &'a Path,
    pub at: Option<chrono::DateTime<chrono::Local>>,
    pub path_hits: &'a [(usize, usize)],
    pub snippets: Vec<Match<'a>>,
}

/// A line with a match: its line in the file from 0, its text, and the byte ranges of the match.
#[derive(Clone, Copy, Debug)]
pub struct Match<'a> {
    pub line: usize,
    pub text: &'a str,
    pub hits: &'a [(usize, usize)],
}

/// The preview: the file, the blocks of its body with the source line that they were rendered
/// around, and the line of the match of the selected row (FIND-3, BUDGET-1).
#[derive(Clone, Copy, Debug)]
pub struct Preview<'a> {
    pub note: &'a Note,
    pub rows: Option<(&'a Kept, usize)>,
    pub line: Option<usize>,
}

/// The Symbols tab: what its query line names, `[deps]`, whether its answer waits, its rows, and
/// the document that opened it (NAV-29, NAV-35, NAV-37).
#[derive(Clone, Copy, Debug)]
pub struct Tab<'a> {
    pub title: Option<&'a str>,
    pub deps: bool,
    pub waits: bool,
    pub rows: &'a [Symbol],
    pub from: &'a Path,
}

impl Find {
    /// What the screen draws of the panel (VIEW-1).
    pub fn view(&self) -> View<'_> {
        let modes = FindMode::order(self.symbols.is_some())
            .iter()
            .map(|m| (m.name(), self.tail(*m), *m == self.mode));
        let rows = self.items.iter().map(|item| {
            let snippets = item
                .snippets
                .iter()
                .map(|s| Match {
                    line: s.line,
                    text: &s.text,
                    hits: &s.hits,
                })
                .collect();
            Row {
                title: &item.title,
                path: &item.path,
                at: item.at,
                path_hits: &item.path_hits,
                snippets,
            }
        });
        let line = self
            .items
            .get(self.sel)
            .and_then(|item| item.snippets.first())
            .map(|s| s.line);
        let preview = self.preview().map(|note| Preview {
            note,
            rows: self.preview_rows(),
            line,
        });
        let tab = self.symbols.as_ref().map(|t| Tab {
            title: t.title(),
            deps: t.deps(),
            waits: t.waits(),
            rows: t.rows(),
            from: t.from(),
        });
        View {
            modes: modes.collect(),
            mode: self.mode,
            symbols: self.mode == FindMode::Symbols,
            notes: self.mode == FindMode::Notes,
            query: &self.query,
            regex: self.regex,
            bad_regex: self.bad_regex,
            order: self.order.name(),
            rank: self.order == find_rules::Order::Rank,
            rows: rows.collect(),
            sel: self.sel,
            more: self.more().then(|| self.on_more()),
            mark: self.mark.as_ref(),
            preview,
            tab,
            walking: self.open && self.files.is_none(),
            searching: self.searching(),
        }
    }

    /// What follows the name of the mode `m` in its tab: the rows of the Symbols tab, or `…` while
    /// they wait; no count for an empty query or `?`; `…` while the search runs; else the count of
    /// the mode, with `+` where a limit cut matches (FIND-63).
    fn tail(&self, m: FindMode) -> String {
        match (
            m,
            self.symbols.as_ref(),
            FindMode::ALL.iter().position(|a| *a == m),
        ) {
            (FindMode::Symbols, Some(tab), _) if tab.waits() => " …".into(),
            (FindMode::Symbols, Some(tab), _) => format!(" {}", tab.rows().len()),
            _ if self.query.trim().is_empty() || self.query.starts_with('?') => String::new(),
            _ if self.running => " …".into(),
            (_, _, Some(i)) => format!(
                " {}{}",
                self.counts[i],
                if self.cut()[i] { "+" } else { "" }
            ),
            (_, _, None) => String::new(),
        }
    }
}
