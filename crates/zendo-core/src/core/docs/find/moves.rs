//! The find panel opens, and its selection moves: by a row, by the wheel and by a page of the rows
//! that the list shows (find-list.md, FIND-78 to FIND-81); the Symbols tab that code opens takes
//! its messages (NAV-29, NAV-30).
use super::msg::{FromCode, Out};
use super::symbols::{Msg as SymbolsMsg, Symbols};
use super::{Cmd, Find, FindMode, WorkerCmd, mode, symbols};
use crate::core::shared::agent_env::Sources;
use std::path::PathBuf;

/// Where the walk of an open looks: the roots and the notes folders, the folder of the syntax
/// plugins, and the config file with the layers of the settings (FIND-18, FIND-50, FIND-57).
type Walked = ((Vec<PathBuf>, Vec<PathBuf>), PathBuf, (PathBuf, Sources));

impl Find {
    /// The panel opens: in Docs mode, or from code in its Symbols tab of the places that code
    /// found or of the symbols of the project (FIND-27, NAV-29); with no ID form, it takes the
    /// default one (FIND-35); the walk of this open reads the rules of `[find]` again (FIND-57).
    pub(super) fn open(
        &mut self,
        (seed, patterns): (&str, Vec<regex::Regex>),
        ((roots, notes), plugins, (config, layers)): Walked,
        code: Option<Box<FromCode>>,
    ) -> Vec<Out> {
        let patterns = if patterns.is_empty() {
            super::query::default_ids()
        } else {
            patterns
        };
        let symbols = code.map(|code| {
            let (title, rows, from, session) = *code;
            Symbols::new(title, rows, (from, session))
        });
        self.query.set(seed);
        let mode = if symbols.is_some() {
            FindMode::Symbols
        } else {
            FindMode::Docs
        };
        (self.mode, self.id_patterns, self.roots, self.symbols) =
            (mode, patterns, (roots.clone(), notes.clone()), symbols);
        self.forget_walk();
        self.search_for(None, false);
        (self.order, self.switched) = (self.rules.order(), false);
        self.opened += 1;
        self.open = true;
        let mut out = vec![Out::Do(Cmd::Worker(WorkerCmd::Walk {
            roots,
            notes,
            plugins,
            config,
            layers,
            open: self.opened,
        }))];
        out.extend(self.run());
        out
    }

    /// The next or the previous mode; the query stays (FIND-21, FIND-24). The list of the new mode
    /// fills its page in dir (`listed`, FIND-75); a page that the old mode asked for stops and
    /// selects nothing in the new one.
    pub(super) fn next_mode(&mut self, back: bool) -> Vec<Out> {
        let order = symbols::mode_order(self.symbols.is_some());
        (self.mode, self.sel, self.page_after) = (mode::step_in(self.mode, back, order), 0, None);
        self.leave_mode().into_iter().chain([Out::List]).collect()
    }

    /// A message of the Symbols tab, while it is there; its request of the symbols of the project.
    pub(super) fn tab(&mut self, msg: SymbolsMsg) -> Option<Out> {
        let ask = self.symbols.as_mut().and_then(|tab| tab.update(msg))?;
        Some(Out::Symbols {
            query: ask.query,
            deps: ask.deps,
            from: ask.from,
        })
    }

    /// The rows of the list: the results, and the row that searches more when it shows.
    fn rows(&self) -> usize {
        self.items.len() + usize::from(self.more())
    }

    /// The selection moves by `by` rows, within the list, and the preview follows.
    pub(super) fn step(&mut self, by: isize) -> Vec<Out> {
        self.sel = self
            .sel
            .saturating_add_signed(by)
            .min(self.rows().saturating_sub(1));
        self.preview_next()
    }

    /// The step of a page of `rows`: the rows of the list from the selection on whose rows on the
    /// screen fit in the page, at least one. A result takes a row and a row for each line of its
    /// snippet; a symbol and the row that searches more, one. So the row that comes to the edge of
    /// the list was at most a page away, and the step skips no row that was visible (FIND-80,
    /// FIND-81).
    pub(super) fn page(&self, down: bool, rows: usize) -> isize {
        let symbols = self.mode == FindMode::Symbols;
        let rows_of = |i: usize| {
            if symbols {
                1
            } else {
                self.items.get(i).map_or(1, |item| 1 + item.snippets.len())
            }
        };
        let passed: Box<dyn Iterator<Item = usize>> = if down {
            Box::new(self.sel..self.rows())
        } else {
            Box::new((0..self.sel).rev())
        };
        let mut sum = 0;
        let fit = passed.take_while(|i| {
            sum += rows_of(*i);
            sum <= rows
        });
        let n = isize::try_from(fit.count().max(1)).unwrap_or(isize::MAX);
        if down { n } else { -n }
    }

    /// `list.open`: the row that searches more searches more; after `?` the agent is asked, only in
    /// Notes; in the Symbols tab the place of the selected symbol opens; else the selected file, at
    /// the line of its match (FIND-11, FIND-41, FIND-64, NAV-29).
    pub(super) fn enter(&mut self) -> Vec<Out> {
        if self.on_more() {
            return self.open_more();
        }
        if let Some(q) = self.query.strip_prefix('?') {
            let notes = self.mode == FindMode::Notes;
            return notes
                .then(|| Out::Ask(q.trim().to_string()))
                .into_iter()
                .collect();
        }
        if self.mode == FindMode::Symbols {
            let row = self
                .symbols
                .as_ref()
                .and_then(|tab| tab.rows().get(self.sel));
            return row.cloned().map(Out::OpenSymbol).into_iter().collect();
        }
        let item = self.items.get(self.sel);
        let open = item.map(|item| Out::Open {
            path: item.path.clone(),
            line: item.snippets.first().map(|s| s.line),
        });
        open.into_iter().collect()
    }

    /// A click on the row `row`: the selection goes there, and the row opens (FIND-78).
    pub(super) fn pick(&mut self, row: usize) -> Vec<Out> {
        let by = isize::try_from(row)
            .unwrap_or(isize::MAX)
            .saturating_sub_unsigned(self.sel);
        let mut out = self.step(by);
        out.extend(self.enter());
        out
    }

    /// A key in the query line: the line of the places that code found takes it, and its edges go
    /// to the first and the last row (NAV-29); any other query line leaves it to the field.
    pub(super) fn line_key(&mut self, edge: Option<bool>) -> Vec<Out> {
        let found = self.mode == FindMode::Symbols
            && self
                .symbols
                .as_ref()
                .is_some_and(|tab| tab.title().is_some());
        if !found {
            return Vec::new();
        }
        let by = match edge {
            Some(end) => {
                if end {
                    isize::MAX / 2
                } else {
                    isize::MIN / 2
                }
            }
            None => 0,
        };
        let mut out = if edge.is_some() {
            self.step(by)
        } else {
            Vec::new()
        };
        out.push(Out::Took);
        out
    }

    /// The active agent session is `session`: the Symbols tab of another session leaves (NAV-7).
    pub(super) fn left(&self, session: usize) -> Vec<Out> {
        self.symbols
            .as_ref()
            .filter(|tab| tab.session() != session)
            .map(|_| Out::Left)
            .into_iter()
            .collect()
    }
}
