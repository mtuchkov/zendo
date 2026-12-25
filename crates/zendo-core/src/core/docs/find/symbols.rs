//! The Symbols tab of the find panel (code-search.md: NAV-29, NAV-30, NAV-34, NAV-35, NAV-37): the
//! places of a search of code, which only code opens. The tab stands between Code and All while the
//! panel that code opened is open; its rows are the symbols that the server gave, and for the
//! symbols of the project its query line takes the query and the button `[deps]`.
use super::{Find, FindItem, FindMode};
use crate::core::shared::find_grep;
use crate::core::shared::lsp::client::Symbol;
use std::path::{Path, PathBuf};

/// What code asked, and what the server gave: a child of the find panel, which changes it with its
/// messages.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Symbols {
    /// The query line names what code asked, as `uses of Store`; none: the line takes the query
    /// of the symbols of the project (`code.symbols`).
    title: Option<String>,
    rows: Vec<Symbol>,
    /// `[deps]`: the symbols of the dependencies too; off when the panel opens (NAV-37).
    deps: bool,
    /// The document where code opened the panel: its server answers.
    from: PathBuf,
    /// The agent session where code opened the panel: the tab goes when the user leaves it.
    session: usize,
    /// The query and `[deps]` of the last request of the symbols of the project, and whether its
    /// answer waits.
    asked: Option<(String, bool)>,
    waits: bool,
}

/// A message of the Symbols tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// The query is this now: the symbols of the project for it, where they are not asked yet.
    Query(String),
    /// The symbols of the project came for the latest request.
    Came(Vec<Symbol>),
    /// `[deps]` on or off, in the tab of the symbols of the project (NAV-37).
    Deps,
}

impl Symbols {
    /// The tab of the places `rows` that code found, under the title `title`; with no title, the
    /// tab of the symbols of the project, whose query the user types (`code.symbols`).
    pub fn new(
        title: Option<String>,
        rows: Vec<Symbol>,
        (from, session): (PathBuf, usize),
    ) -> Symbols {
        Symbols {
            title,
            rows,
            deps: false,
            from,
            session,
            asked: None,
            waits: false,
        }
    }

    /// The agent session where code opened the panel.
    pub fn session(&self) -> usize {
        self.session
    }

    /// What the query line names; none: it takes the query.
    pub fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }

    pub fn rows(&self) -> &[Symbol] {
        &self.rows
    }

    /// `[deps]` is on (NAV-37).
    pub fn deps(&self) -> bool {
        self.deps
    }

    /// The file of code that opened the tab: its server answers the searches.
    pub fn from(&self) -> &Path {
        &self.from
    }

    /// The answer of the symbols of the project waits.
    pub fn waits(&self) -> bool {
        self.waits
    }

    /// A message of the tab; the request of the symbols of the project for the parent. The places
    /// that code found ask nothing; an empty query asks nothing of the server and shows no row.
    pub fn update(&mut self, msg: Msg) -> Option<Ask> {
        if self.title.is_some() {
            return None;
        }
        let query = match msg {
            Msg::Query(query) => query,
            Msg::Came(rows) => {
                (self.rows, self.waits) = (rows, false);
                return None;
            }
            Msg::Deps => {
                self.deps = !self.deps;
                self.asked
                    .as_ref()
                    .map(|(q, _)| q.clone())
                    .unwrap_or_default()
            }
        };
        let now = (query.clone(), self.deps);
        if self.asked.as_ref() == Some(&now) {
            return None;
        }
        (self.asked, self.waits) = (Some(now), !query.is_empty());
        if query.is_empty() {
            self.rows.clear();
        }
        Some(Ask {
            query,
            deps: self.deps,
            from: self.from.clone(),
        })
    }
}

/// What the Symbols tab asks of the parent: the symbols of the project for the query, with the
/// dependencies where `deps`, from the server of `from`; an empty query asks nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    pub query: String,
    pub deps: bool,
    pub from: PathBuf,
}

impl FindMode {
    /// The modes in the order of `tab`: the Symbols tab, while it is there, before All (NAV-34).
    pub fn order(symbols: bool) -> &'static [FindMode] {
        const WITH: [FindMode; 5] = [
            FindMode::Notes,
            FindMode::Docs,
            FindMode::Code,
            FindMode::Symbols,
            FindMode::All,
        ];
        if symbols { &WITH } else { &FindMode::ALL }
    }

    /// The next mode of `order`, round from the last back to the first; or the previous one.
    pub fn step_in(self, back: bool, order: &[FindMode]) -> Self {
        let n = order.len();
        let i = order.iter().position(|m| *m == self).unwrap_or(0);
        order[(i + if back { n - 1 } else { 1 }) % n]
    }
}

impl Find {
    /// The Symbols tab, while the panel that code opened is open (NAV-30).
    #[cfg(test)]
    pub fn symbols(&self) -> Option<&Symbols> {
        self.symbols.as_ref()
    }

    /// The rows of the Symbols tab as rows of the list: the place of each, for the preview and
    /// `enter` (NAV-29).
    pub(super) fn symbol_items(&self) -> Vec<FindItem> {
        let rows = self.symbols.iter().flat_map(|s| s.rows.iter());
        rows.map(|r| {
            let snippet = find_grep::Snippet {
                line: r.place.line,
                text: r.place.text.trim().to_string(),
                hits: Vec::new(),
            };
            FindItem {
                path: r.place.path.clone(),
                title: r.name.clone(),
                at: None,
                snippets: vec![snippet],
                path_hits: Vec::new(),
            }
        })
        .collect()
    }
}
