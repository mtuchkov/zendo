//! The query of the find panel and its search, the lists that come back, and the preview that
//! follows the selection (find.md, find-regex.md, find-sort.md, find-preview.md; ADR 0017).
use super::msg::Out;
use super::symbols::Msg as SymbolsMsg;
use super::{Cmd, Find, FindItem, FindMode, WorkerCmd};
use crate::core::shared::find_grep::Ask;
use crate::core::shared::find_rules;
use crate::text::find_member::{self, NEW_LINE};
use std::path::PathBuf;

impl Find {
    /// The user chose the order `order`: it stays until the panel closes, and the search runs
    /// again from the first row (FIND-59, FIND-60, FIND-64).
    pub(super) fn sort(&mut self, order: find_rules::Order) -> Vec<Out> {
        (self.order, self.switched) = (order, true);
        self.again()
    }

    /// The search runs again from the first row: of the query, or while the expression of `[.*]`
    /// does not compile, of the last valid query, so that the list shows its results in the order
    /// of now and no match of an older search (FIND-46, FIND-59).
    pub(super) fn again(&mut self) -> Vec<Out> {
        if !self.bad_regex {
            return self.run();
        }
        let (ask, blank) = (self.searched().cloned(), self.blank());
        self.search(ask, blank)
    }

    /// The preview has a new size on the screen: the preview of the selected row is asked for
    /// again when it grew.
    pub(super) fn fit(&mut self, width: usize, height: usize) -> Vec<Out> {
        let grew = self.size.is_none_or(|(w, h)| w != width || h < height);
        self.size = Some((width, height));
        self.previewed = self.previewed.take().filter(|_| !grew);
        self.preview_next()
    }

    /// `esc`: the panel closes, the search stops, and the files, the matches and the Symbols tab go
    /// (FIND-12, NAV-34; ADR 0038).
    pub(super) fn close(&mut self) -> Vec<Out> {
        self.seq += 1;
        (self.items, self.running, self.symbols) = (Vec::new(), false, None);
        self.forget_walk();
        self.open = false;
        let mut out = vec![
            Out::Back,
            Out::Do(Cmd::Worker(WorkerCmd::Close { seq: self.seq })),
        ];
        out.extend(self.preview_next());
        out
    }

    /// The rows of the mode, and the file of its last row; the titles that they lack are read, and
    /// the list is made again.
    pub(super) fn listed(
        &mut self,
        (counts, cut): ([usize; 4], [bool; 4]),
        items: Vec<FindItem>,
        (wanted, last): (Vec<PathBuf>, Option<PathBuf>),
    ) -> Vec<Out> {
        self.last = last;
        // The row that searches more stays selected when the list grows (FIND-70); below no row it
        // is the first row, and the first file takes its place.
        let on_more = self.on_more() && !self.items.is_empty();
        let symbols = self.mode == FindMode::Symbols;
        let items = if symbols { self.symbol_items() } else { items };
        (self.counts, self.cut, self.items) = (counts, cut, items);
        let last = (self.items.len() + usize::from(self.more())).saturating_sub(1);
        self.sel = if on_more { last } else { self.sel.min(last) };
        self.select_page(!wanted.is_empty());
        let wanted: Vec<PathBuf> = wanted
            .into_iter()
            .filter(|path| self.asked.insert(path.clone()))
            .collect();
        let titles = (!wanted.is_empty()).then_some(Out::Do(Cmd::Titles { paths: wanted }));
        // The Symbols tab has no pages of dir.
        let fill = if symbols {
            Vec::new()
        } else {
            self.fill_mode()
        };
        titles
            .into_iter()
            .chain(self.preview_next())
            .chain(fill)
            .collect()
    }

    /// The preview follows the selected row: the file is read, and the last preview shows until
    /// it comes. No row: no preview.
    pub(super) fn preview_next(&mut self) -> Vec<Out> {
        // The size of the preview comes with the first fit of the screen: the read waits for it.
        let Some(size) = self.size else {
            return Vec::new();
        };
        let wanted = self.items.get(self.sel).map(|item| {
            (
                item.path.clone(),
                item.snippets.first().map_or(0, |s| s.line),
            )
        });
        if wanted == self.previewed {
            return Vec::new();
        }
        self.previewed = wanted.clone();
        let (ticket, replaced) = self.preview.start();
        let cancel = replaced.map(Out::Cancel);
        match wanted {
            Some((path, line)) => cancel
                .into_iter()
                .chain([Out::Do(Cmd::Preview {
                    ticket,
                    path,
                    line,
                    width: size.0,
                    height: size.1,
                })])
                .collect(),
            None => {
                self.preview.resolve(ticket, None);
                self.rows = None;
                cancel.into_iter().collect()
            }
        }
    }

    /// The search by path now, the search in the text on the worker; a regular expression that
    /// does not compile keeps the results of the last valid query (FIND-37, FIND-46).
    pub(super) fn run(&mut self) -> Vec<Out> {
        let symbols = self.tab(SymbolsMsg::Query(self.query.trim().to_string()));
        let ask = self.ask();
        self.bad_regex = matches!(&ask, Some(Ask::Text { query, regex: true }) if regex::Regex::new(query).is_err());
        if self.bad_regex {
            return symbols.into_iter().collect();
        }
        let blank = self.query.trim().is_empty();
        symbols.into_iter().chain(self.search(ask, blank)).collect()
    }

    /// Search for `ask` from the first row; `blank`: the query is empty.
    fn search(&mut self, ask: Option<Ask>, blank: bool) -> Vec<Out> {
        self.seq += 1;
        self.forget_hits();
        self.mark = ask.as_ref().and_then(Ask::mark);
        (self.running, self.sel) = (ask.is_some(), 0);
        self.search_for(ask.clone(), blank);
        let seq = self.seq;
        let dir = self.first_page();
        let cmd = match ask {
            Some(ask) => WorkerCmd::Search { seq, ask, dir },
            None => WorkerCmd::Stop { seq },
        };
        vec![Out::Do(Cmd::Worker(cmd)), Out::List]
    }

    /// What the worker looks for: nothing for an empty query and for `?` (FIND-41). A query
    /// across lines is text, also when it starts with `#` or `?` (FIND-20).
    pub(in crate::core) fn ask(&self) -> Option<Ask> {
        let q = self.query.trim();
        if q.contains(NEW_LINE) {
            return Some(Ask::Lines(q.to_string()));
        }
        match q.chars().next()? {
            '?' => None,
            '#' => {
                let w = q[1..].trim().to_string();
                // The patterns that the whole word matches: the word has the form of their IDs.
                let whole = |p: &&regex::Regex| {
                    p.find(&w)
                        .is_some_and(|m| m.start() == 0 && m.end() == w.len())
                };
                let patterns: Vec<regex::Regex> =
                    self.id_patterns.iter().filter(whole).cloned().collect();
                (!w.is_empty()).then(|| {
                    if patterns.is_empty() {
                        Ask::Tag(w.clone())
                    } else {
                        Ask::Id {
                            word: w.clone(),
                            patterns,
                        }
                    }
                })
            }
            _ => Some(Ask::Text {
                query: q.to_string(),
                regex: self.regex,
            }),
        }
    }
}

/// The default form of a requirement ID (FIND-35).
pub(super) fn default_ids() -> Vec<regex::Regex> {
    vec![regex::Regex::new(find_member::DEFAULT_ID).expect("the default compiles")]
}
