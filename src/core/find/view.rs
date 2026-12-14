//! What the screen draws of the find panel that the panel decides (VIEW-1; find-modes.md,
//! code-search.md): the tabs of its modes with their counts, and which mode is in view.
use super::{Find, FindMode};

/// The view of the find panel: plain data for the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    /// The tabs of the modes, left to right: the name, what follows it (the count, `+` where a
    /// limit cut matches, `…` while it waits), and whether it is the mode in view (FIND-21,
    /// FIND-63, NAV-30).
    pub modes: Vec<(&'static str, String, bool)>,
    /// The Symbols tab is the mode in view: its rows are the places of a search of code (NAV-29).
    pub symbols: bool,
    /// Notes is the mode in view: `?` asks the agent about all notes (FIND-41).
    pub notes: bool,
}

impl Find {
    /// What the screen draws of the panel (VIEW-1).
    pub fn view(&self) -> View {
        let modes = FindMode::order(self.symbols.is_some())
            .iter()
            .map(|m| (m.name(), self.tail(*m), *m == self.mode));
        View {
            modes: modes.collect(),
            symbols: self.mode == FindMode::Symbols,
            notes: self.mode == FindMode::Notes,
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
