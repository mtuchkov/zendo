//! The find panel opens, and its selection moves: by a row, by the wheel and by a page of the rows
//! that the list shows (find-list.md, FIND-78 to FIND-81); the Symbols tab that code opens takes
//! its messages (NAV-29, NAV-30).
use super::find_msg::Out;
use super::find_symbols::{Msg as SymbolsMsg, Symbols};
use super::{Find, FindMode};
use crate::core::app::FindCmd;
use crate::setup::config::layers::Sources;
use std::path::PathBuf;

/// Where the walk of an open looks: the roots and the notes folders, the folder of the syntax
/// plugins, and the config file with the layers of the settings (FIND-18, FIND-50, FIND-57).
type Walked = ((Vec<PathBuf>, Vec<PathBuf>), PathBuf, (PathBuf, Sources));

impl Find {
    /// The panel opens: in Docs mode, or from code in its Symbols tab (FIND-27, NAV-29); the walk
    /// of this open reads the rules of `[find]` again (FIND-57).
    pub(in crate::core::app::find::model) fn open(&mut self, (seed, patterns): (&str, Vec<regex::Regex>), ((roots, notes), plugins, (config, layers)): Walked, symbols: Option<Symbols>) -> Vec<Out> {
        self.query.set(seed);
        let mode = if symbols.is_some() { FindMode::Symbols } else { FindMode::Docs };
        (self.mode, self.id_patterns, self.roots, self.symbols) = (mode, patterns, (roots.clone(), notes.clone()), symbols);
        self.forget_walk();
        self.search_for(None, false);
        (self.order, self.switched) = (self.rules.order(), false);
        self.opened += 1;
        let mut out = vec![Out::Cmd(FindCmd::Walk { roots, notes, plugins, config, layers, open: self.opened })];
        out.extend(self.run());
        out
    }

    /// A message of the Symbols tab, while it is there; its request of the symbols of the project.
    pub(in crate::core::app::find::model) fn tab(&mut self, msg: SymbolsMsg) -> Option<Out> {
        self.symbols.as_mut().and_then(|tab| tab.update(msg)).map(Out::Symbols)
    }

    /// The rows of the list: the results, and the row that searches more when it shows.
    fn rows(&self) -> usize {
        self.items.len() + usize::from(self.more())
    }

    /// The selection moves by `by` rows, within the list, and the preview follows.
    pub(in crate::core::app::find::model) fn step(&mut self, by: isize) -> Vec<Out> {
        self.sel = self.sel.saturating_add_signed(by).min(self.rows().saturating_sub(1));
        self.preview_next()
    }

    /// The step of a page of `rows`: the rows of the list from the selection on whose rows on the
    /// screen fit in the page, at least one. A result takes a row and a row for each line of its
    /// snippet; a symbol and the row that searches more, one. So the row that comes to the edge of
    /// the list was at most a page away, and the step skips no row that was visible (FIND-80,
    /// FIND-81).
    pub(in crate::core::app::find::model) fn page(&self, down: bool, rows: usize) -> isize {
        let symbols = self.mode == FindMode::Symbols;
        let rows_of = |i: usize| if symbols { 1 } else { self.items.get(i).map_or(1, |item| 1 + item.snippets.len()) };
        let passed: Box<dyn Iterator<Item = usize>> = if down { Box::new(self.sel..self.rows()) } else { Box::new((0..self.sel).rev()) };
        let mut sum = 0;
        let fit = passed.take_while(|i| {
            sum += rows_of(*i);
            sum <= rows
        });
        let n = isize::try_from(fit.count().max(1)).unwrap_or(isize::MAX);
        if down { n } else { -n }
    }
}
