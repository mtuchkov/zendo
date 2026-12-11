//! The find panel as a component (COMP-1, COMP-4; find.md, find-modes.md, find-regex.md): it opens
//! and closes, steps through its modes and rows, and asks the worker for the query (ADR 0017). The
//! parent makes the lists from the documents, loads the preview, and gives back the screen that
//! the panel stood over (COMP-7).
use super::find_symbols::{Ask as SymbolsAsk, Msg as SymbolsMsg, Symbols};
use super::{Find, FindItem, FindMode};
use crate::core::app::{FindCmd, Note, Ticket};
use crate::docs::grep::{self, Ask};
use std::path::PathBuf;

/// A message of the find panel.
#[derive(Debug)]
pub enum Msg {
    /// The panel opens with the query `seed`, the ID forms `patterns` and the folders `roots` to
    /// walk (FIND-1, FIND-34, FIND-39); from code, in its Symbols tab (NAV-29).
    Open { seed: String, patterns: Vec<regex::Regex>, roots: Vec<PathBuf>, symbols: Option<Symbols> },
    /// `esc`: the panel closes.
    Close,
    /// The next or the previous mode; the query stays (FIND-21, FIND-24).
    Mode { back: bool },
    /// The next or the previous row.
    Move { down: bool },
    /// The selection moves by this many rows, within the list: the wheel, a click.
    Step(isize),
    /// `PageUp` or `PageDown`: the selection moves by a page of the `rows` that the list shows
    /// (FIND-80).
    Page { down: bool, rows: usize },
    /// The symbols of the project that the server gave for the latest query (NAV-29).
    Symbols(Vec<crate::lsp::client::Symbol>),
    /// `[deps]`: the symbols of the dependencies on or off (NAV-37).
    Deps,
    /// `[.*]`: the regular expression on or off (FIND-44).
    Regex,
    /// The query changed: the search runs again (FIND-37).
    Run,
    /// The note pane shows `path` now (FIND-6); at the start, the open document counts as seen.
    Seen(PathBuf),
    Started(Option<PathBuf>),
    /// What the worker sent: the files of the walk, or the matches of a query; `open`: the panel
    /// is open (FIND-36).
    Found { out: grep::Out, open: bool },
    /// The titles and the text test of files came.
    Titles { metas: Vec<(PathBuf, String, bool)>, open: bool },
    /// The lists of the query, made by the parent: the counts of every mode, the rows of this one,
    /// and the files whose titles the rows lack.
    Listed { counts: [usize; 4], items: Vec<FindItem>, wanted: Vec<PathBuf> },
    /// The file of a preview came, with the blocks of its body.
    PreviewRead { ticket: Ticket, note: Option<Note>, kept: Option<Box<crate::text::markdown::Kept>> },
    /// The preview has this width and height on the screen: a preview of another width, or of
    /// a lower screen, is asked for again.
    Fit { width: usize, height: usize },
    /// A key or a paste in the query (TEXT-1, TEXT-3).
    Field(crate::core::app::files_field::FieldMsg),
}

/// What the find panel tells its parent.
#[derive(Clone, Debug)]
pub enum Out {
    /// A command for the worker.
    Cmd(FindCmd),
    /// Make the list of the mode again.
    List,
    /// Read the file of the preview, and render the rows of a screen of `size` around `line`.
    Preview { ticket: Ticket, path: PathBuf, line: usize, size: (usize, usize) },
    /// Read the titles of these files.
    Titles(Vec<PathBuf>),
    /// The screen under the panel comes back (FIND-12).
    Back,
    /// The read of the preview with this ticket is old: a newer one replaced it, or the panel
    /// closed (TICKET-6, TICKET-7).
    Cancel(Ticket),
    /// `path` is the most recent file (FIND-4).
    Recent(PathBuf),
    /// What a key did in the query.
    Typed(crate::text::field::Typed),
    /// Ask the server for the symbols of the project (NAV-29, NAV-37).
    Symbols(SymbolsAsk),
}

impl Find {
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Open { seed, patterns, roots, symbols } => self.open(&seed, patterns, roots, symbols),
            Msg::Close => self.close(),
            Msg::Mode { back } => {
                (self.mode, self.sel) = (self.mode.step_in(back, FindMode::order(self.symbols.is_some())), 0);
                vec![Out::List]
            }
            Msg::Move { down } => self.step(if down { 1 } else { -1 }),
            Msg::Step(by) => self.step(by),
            Msg::Page { down, rows } => self.step(self.page(down, rows)),
            Msg::Symbols(rows) => {
                self.tab(SymbolsMsg::Came(rows));
                vec![Out::List]
            }
            // `[deps]` stands only in the Symbols tab (NAV-37).
            Msg::Deps if self.mode == FindMode::Symbols => self.tab(SymbolsMsg::Deps).into_iter().collect(),
            Msg::Deps => Vec::new(),
            Msg::Regex => {
                self.regex = !self.regex;
                self.run()
            }
            Msg::Run => self.run(),
            Msg::Seen(path) if self.seen.as_ref() != Some(&path) => {
                self.seen = Some(path.clone());
                vec![Out::Recent(path)]
            }
            Msg::Seen(_) => Vec::new(),
            Msg::Started(seen) => {
                self.seen = seen;
                Vec::new()
            }
            Msg::Found { out: grep::Out::Files(files), open: true } => {
                self.files = Some(files);
                vec![Out::List]
            }
            Msg::Found { out: grep::Out::Hits { seq, hits }, .. } if seq == self.seq => {
                (self.hits, self.running) = (hits, false);
                vec![Out::List]
            }
            Msg::Found { .. } => Vec::new(),
            Msg::Titles { metas, open } => {
                self.meta.extend(metas.into_iter().map(|(path, title, text)| (path, (title, text))));
                open.then_some(Out::List).into_iter().collect()
            }
            Msg::Listed { counts, items, wanted } => self.listed(counts, items, wanted),
            Msg::PreviewRead { ticket, note, kept } => {
                if self.preview.resolve(ticket, note) {
                    self.rows = kept;
                }
                Vec::new()
            }
            Msg::Fit { width, height } => self.fit(width, height),
            Msg::Field(what) => vec![Out::Typed(crate::core::app::files_field::type_in(&mut self.query, what))],
        }
    }

    /// The panel opens: in Docs mode, or from code in its Symbols tab (FIND-27, NAV-29).
    fn open(&mut self, seed: &str, patterns: Vec<regex::Regex>, roots: Vec<PathBuf>, symbols: Option<Symbols>) -> Vec<Out> {
        self.query.set(seed);
        let mode = if symbols.is_some() { FindMode::Symbols } else { FindMode::Docs };
        (self.mode, self.files, self.hits, self.id_patterns, self.symbols) = (mode, None, Vec::new(), patterns, symbols);
        self.forget_meta();
        let mut out = vec![Out::Cmd(FindCmd::Walk(roots))];
        out.extend(self.run());
        out
    }

    /// The panel closes, with its Symbols tab (NAV-34).
    fn close(&mut self) -> Vec<Out> {
        self.seq += 1;
        (self.files, self.hits, self.items, self.running, self.symbols) = (None, Vec::new(), Vec::new(), false, None);
        self.forget_meta();
        let mut out = vec![Out::Back, Out::Cmd(FindCmd::Stop { seq: self.seq })];
        out.extend(self.preview_next());
        out
    }

    /// A message of the Symbols tab, while it is there; its request of the symbols of the project.
    fn tab(&mut self, msg: SymbolsMsg) -> Option<Out> {
        self.symbols.as_mut().and_then(|tab| tab.update(msg)).map(Out::Symbols)
    }

    /// The selection moves by `by` rows, within the list, and the preview follows.
    fn step(&mut self, by: isize) -> Vec<Out> {
        self.sel = self.sel.saturating_add_signed(by).min(self.items.len().saturating_sub(1));
        self.preview_next()
    }

    /// The step of a page of `rows`: the results from the selection on whose rows on the screen
    /// fit in the page, at least one. A result takes a row and a row for each line of its snippet;
    /// a symbol, one. So the result that comes to the edge of the list was at most a page away,
    /// and the step skips no row that was visible (FIND-80, FIND-81).
    fn page(&self, down: bool, rows: usize) -> isize {
        let symbols = self.mode == FindMode::Symbols;
        let rows_of = |i: usize| if symbols { 1 } else { 1 + self.items[i].snippets.len() };
        let passed: Box<dyn Iterator<Item = usize>> = if down { Box::new(self.sel..self.items.len()) } else { Box::new((0..self.sel).rev()) };
        let mut sum = 0;
        let fit = passed.take_while(|i| {
            sum += rows_of(*i);
            sum <= rows
        });
        let n = fit.count().max(1) as isize;
        if down { n } else { -n }
    }

    /// The preview has a new size on the screen: the preview of the selected row is asked for
    /// again when it grew.
    fn fit(&mut self, width: usize, height: usize) -> Vec<Out> {
        let grew = self.size.is_none_or(|(w, h)| w != width || h < height);
        self.size = Some((width, height));
        self.previewed = self.previewed.take().filter(|_| !grew);
        self.preview_next()
    }

    /// The rows of the mode; the titles that they lack are read, and the list is made again.
    fn listed(&mut self, counts: [usize; 4], items: Vec<FindItem>, wanted: Vec<PathBuf>) -> Vec<Out> {
        let items = if self.mode == FindMode::Symbols { self.symbol_items() } else { items };
        (self.counts, self.items) = (counts, items);
        self.sel = self.sel.min(self.items.len().saturating_sub(1));
        let wanted: Vec<PathBuf> = wanted.into_iter().filter(|path| self.asked.insert(path.clone())).collect();
        let titles = (!wanted.is_empty()).then_some(Out::Titles(wanted));
        titles.into_iter().chain(self.preview_next()).collect()
    }

    /// The preview follows the selected row: the file is read, and the last preview shows until
    /// it comes. No row: no preview.
    fn preview_next(&mut self) -> Vec<Out> {
        // The size of the preview comes with the first fit of the screen: the read waits for it.
        let Some(size) = self.size else { return Vec::new() };
        let wanted = self.items.get(self.sel).map(|item| (item.path.clone(), item.snippets.first().map_or(0, |s| s.line)));
        if wanted == self.previewed {
            return Vec::new();
        }
        self.previewed = wanted.clone();
        let (ticket, replaced) = self.preview.start();
        let cancel = replaced.map(Out::Cancel);
        match wanted {
            Some((path, line)) => cancel.into_iter().chain([Out::Preview { ticket, path, line, size }]).collect(),
            None => {
                self.preview.resolve(ticket, None);
                self.rows = None;
                cancel.into_iter().collect()
            }
        }
    }

    /// The search by path now, the search in the text on the worker; a regular expression that
    /// does not compile keeps the results of the last valid query (FIND-37, FIND-46).
    fn run(&mut self) -> Vec<Out> {
        let symbols = self.tab(SymbolsMsg::Query(self.query.trim().to_string()));
        let ask = self.ask();
        self.bad_regex = matches!(&ask, Some(Ask::Text { query, regex: true }) if regex::Regex::new(query).is_err());
        if self.bad_regex {
            return symbols.into_iter().collect();
        }
        self.seq += 1;
        self.hits.clear();
        self.mark = ask.as_ref().and_then(Ask::mark);
        (self.running, self.sel) = (ask.is_some(), 0);
        let seq = self.seq;
        let cmd = match ask {
            Some(ask) => FindCmd::Search { seq, ask },
            None => FindCmd::Stop { seq },
        };
        symbols.into_iter().chain([Out::Cmd(cmd), Out::List]).collect()
    }

    /// What the worker looks for: nothing for an empty query and for `?` (FIND-41). A query
    /// across lines is text, also when it starts with `#` or `?` (FIND-20).
    fn ask(&self) -> Option<Ask> {
        let q = self.query.trim();
        if q.contains(crate::docs::search::NEW_LINE) {
            return Some(Ask::Lines(q.to_string()));
        }
        match q.chars().next()? {
            '?' => None,
            '#' => {
                let w = q[1..].trim().to_string();
                // The patterns that the whole word matches: the word has the form of their IDs.
                let whole = |p: &&regex::Regex| p.find(&w).is_some_and(|m| m.start() == 0 && m.end() == w.len());
                let patterns: Vec<regex::Regex> = self.id_patterns.iter().filter(whole).cloned().collect();
                (!w.is_empty()).then(|| if patterns.is_empty() { Ask::Tag(w.clone()) } else { Ask::Id { word: w.clone(), patterns } })
            }
            _ => Some(Ask::Text { query: q.to_string(), regex: self.regex }),
        }
    }
}

/// The default form of a requirement ID, for the parent.
pub(crate) fn default_ids() -> Vec<regex::Regex> {
    vec![regex::Regex::new(grep::DEFAULT_ID).expect("the default compiles")]
}

#[cfg(test)]
#[path = "find_msg_tests.rs"]
mod tests;
