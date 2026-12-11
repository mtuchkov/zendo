//! The find panel as a component (COMP-1, COMP-4; find.md, find-modes.md, find-regex.md): it opens
//! and closes, steps through its modes and rows, and asks the worker for the query (ADR 0017). The
//! parent makes the lists from the documents, loads the preview, and gives back the screen that
//! the panel stood over (COMP-7).
use super::{Find, FindItem, FindMode};
use crate::core::app::{FindCmd, Note, Ticket};
use crate::docs::grep::{self, Ask};
use std::path::PathBuf;

/// A message of the find panel.
#[derive(Debug)]
pub enum Msg {
    /// The panel opens with the query `seed`, the ID forms `patterns`, the folders `roots` to walk
    /// with the notes folders,
    /// the folder of the syntax plugins `plugins`, and the config file and the profile of the
    /// settings (FIND-1, FIND-34, FIND-39, FIND-57).
    Open { seed: String, patterns: Vec<regex::Regex>, roots: (Vec<PathBuf>, Vec<PathBuf>), plugins: PathBuf, settings: (PathBuf, crate::setup::config::layers::Sources) },
    /// `esc`: the panel closes.
    Close,
    /// The next or the previous mode; the query stays (FIND-21, FIND-24).
    Mode { back: bool },
    /// The next or the previous row.
    Move { down: bool },
    /// `[.*]`: the regular expression on or off (FIND-44).
    Regex,
    /// The order button or `list.sort`: the other order (FIND-59).
    Sort,
    /// The row that searches more is opened: the order of the paths (FIND-64).
    More,
    /// The query changed: the search runs again (FIND-37).
    Run,
    /// The note pane shows `path` now (FIND-6); at the start, the open document counts as seen.
    Seen(PathBuf),
    Started(Option<PathBuf>),
    /// The rules of `[find]` of the start, until a walk reads them again (FIND-52, FIND-57).
    Rules(Box<crate::docs::find_rules::FindRules>),
    /// What the worker sent: the files of the walk, or the matches of a query; `open`: the panel
    /// is open (FIND-36).
    Found { out: grep::Out, open: bool },
    /// The titles and the text test of files came.
    Titles { metas: Vec<(PathBuf, String, bool)>, open: bool },
    /// The lists of the query, made by the parent: the counts of every mode, the modes that a limit
    /// cut, the rows of this one, the files whose titles the rows lack, and the file of the last row,
    /// also of a row that waits for its title.
    Listed { counts: [usize; 4], cut: [bool; 4], items: Vec<FindItem>, wanted: Vec<PathBuf>, last: Option<PathBuf> },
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
}

impl Find {
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Open { seed, patterns, roots: (roots, notes), plugins, settings: (config, layers) } => {
                self.query.set(&seed);
                (self.mode, self.id_patterns, self.roots) = (FindMode::Docs, patterns, (roots.clone(), notes.clone()));
                self.forget_walk();
                self.search_for(None, false);
                (self.order, self.switched) = (self.rules.order(), false);
                self.opened += 1;
                let mut out = vec![Out::Cmd(FindCmd::Walk { roots, notes, plugins, config, layers, open: self.opened })];
                out.extend(self.run());
                out
            }
            Msg::Close => self.close(),
            Msg::Mode { back } => {
                // The list of the new mode fills its page in dir (`listed`, FIND-75); a page that
                // the old mode asked for stops and selects nothing in the new one.
                (self.mode, self.sel, self.page_after) = (self.mode.step(back), 0, None);
                self.leave_mode().into_iter().chain([Out::List]).collect()
            }
            Msg::Move { down } => {
                let last = (self.items.len() + usize::from(self.more())).saturating_sub(1);
                self.sel = if down { (self.sel + 1).min(last) } else { self.sel.saturating_sub(1) };
                self.preview_next()
            }
            Msg::Regex => {
                self.regex = !self.regex;
                self.run()
            }
            Msg::Sort => self.sort(self.order.other()),
            Msg::More if self.on_more() => self.open_more(),
            Msg::More => Vec::new(),
            Msg::Run => self.run(),
            Msg::Seen(path) if self.seen.as_ref() != Some(&path) => {
                self.seen = Some(path.clone());
                vec![Out::Recent(path)]
            }
            Msg::Seen(_) => Vec::new(),
            Msg::Rules(rules) => {
                self.rules = *rules;
                Vec::new()
            }
            Msg::Started(seen) => {
                self.seen = seen;
                Vec::new()
            }
            Msg::Found { out, open } => self.found(out, open),
            Msg::Titles { metas, open } => {
                self.meta.extend(metas.into_iter().map(|(path, title, text)| (path, (title, text))));
                open.then_some(Out::List).into_iter().collect()
            }
            Msg::Listed { counts, cut, items, wanted, last } => self.listed((counts, cut), items, (wanted, last)),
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

    /// The user chose the order `order`: it stays until the panel closes, and the search runs
    /// again from the first row (FIND-59, FIND-60, FIND-64).
    pub(in crate::core::app::find::model) fn sort(&mut self, order: crate::docs::find_rules::Order) -> Vec<Out> {
        (self.order, self.switched) = (order, true);
        self.again()
    }

    /// The search runs again from the first row: of the query, or while the expression of `[.*]`
    /// does not compile, of the last valid query, so that the list shows its results in the order
    /// of now and no match of an older search (FIND-46, FIND-59).
    pub(in crate::core::app::find::model) fn again(&mut self) -> Vec<Out> {
        if !self.bad_regex {
            return self.run();
        }
        let (ask, blank) = (self.searched().cloned(), self.blank());
        self.search(ask, blank)
    }

    /// The preview has a new size on the screen: the preview of the selected row is asked for
    /// again when it grew.
    fn fit(&mut self, width: usize, height: usize) -> Vec<Out> {
        let grew = self.size.is_none_or(|(w, h)| w != width || h < height);
        self.size = Some((width, height));
        self.previewed = self.previewed.take().filter(|_| !grew);
        self.preview_next()
    }

    /// `esc`: the panel closes, the search stops, and the files and the matches go (FIND-12; ADR 0038).
    fn close(&mut self) -> Vec<Out> {
        self.seq += 1;
        (self.items, self.running) = (Vec::new(), false);
        self.forget_walk();
        let mut out = vec![Out::Back, Out::Cmd(FindCmd::Close { seq: self.seq })];
        out.extend(self.preview_next());
        out
    }

    /// The rows of the mode, and the file of its last row; the titles that they lack are read, and
    /// the list is made again.
    fn listed(&mut self, (counts, cut): ([usize; 4], [bool; 4]), items: Vec<FindItem>, (wanted, last): (Vec<PathBuf>, Option<PathBuf>)) -> Vec<Out> {
        self.last = last;
        // The row that searches more stays selected when the list grows (FIND-70); below no row it
        // is the first row, and the first file takes its place.
        let on_more = self.on_more() && !self.items.is_empty();
        (self.counts, self.cut, self.items) = (counts, cut, items);
        let last = (self.items.len() + usize::from(self.more())).saturating_sub(1);
        self.sel = if on_more { last } else { self.sel.min(last) };
        self.select_page(!wanted.is_empty());
        let wanted: Vec<PathBuf> = wanted.into_iter().filter(|path| self.asked.insert(path.clone())).collect();
        let titles = (!wanted.is_empty()).then_some(Out::Titles(wanted));
        titles.into_iter().chain(self.preview_next()).chain(self.fill_mode()).collect()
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
        let ask = self.ask();
        self.bad_regex = matches!(&ask, Some(Ask::Text { query, regex: true }) if regex::Regex::new(query).is_err());
        if self.bad_regex {
            return Vec::new();
        }
        let blank = self.query.trim().is_empty();
        self.search(ask, blank)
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
            Some(ask) => FindCmd::Search { seq, ask, dir },
            None => FindCmd::Stop { seq },
        };
        vec![Out::Cmd(cmd), Out::List]
    }

    /// What the worker looks for: nothing for an empty query and for `?` (FIND-41). A query
    /// across lines is text, also when it starts with `#` or `?` (FIND-20).
    pub(crate) fn ask(&self) -> Option<Ask> {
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
