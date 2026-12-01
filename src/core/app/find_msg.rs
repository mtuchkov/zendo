//! The find panel as a component (COMP-1, COMP-4; find.md, find-modes.md, find-regex.md): it opens
//! and closes, steps through its modes and rows, and asks the worker for the query (ADR 0017). The
//! parent makes the lists from the documents, loads the preview, and gives back the screen that
//! the panel stood over (COMP-7).
use super::{Find, FindMode};
use crate::app::{FindCmd, Focus};
use crate::docs::grep::{self, Ask};
use std::path::PathBuf;

/// A message of the find panel.
#[derive(Clone, Debug)]
pub enum Msg {
    /// The panel opens over the focus and the full screen `back`, with the query `seed`, the ID
    /// forms `patterns` and the folders `roots` to walk (FIND-1, FIND-12, FIND-34, FIND-39).
    Open { seed: String, back: (Focus, Option<usize>), patterns: Vec<regex::Regex>, roots: Vec<PathBuf> },
    /// `esc`: the panel closes.
    Close,
    /// The next or the previous mode; the query stays (FIND-21, FIND-24).
    Mode { back: bool },
    /// The next or the previous row.
    Move { down: bool },
    /// `[.*]`: the regular expression on or off (FIND-44).
    Regex,
    /// The query changed: the search runs again (FIND-37).
    Run,
    /// The note pane shows `path` now (FIND-6).
    Seen(PathBuf),
}

/// What the find panel tells its parent.
#[derive(Clone, Debug)]
pub enum Out {
    /// A command for the worker.
    Cmd(FindCmd),
    /// Make the list of the mode again.
    List,
    /// Load the preview of the selected row.
    Preview,
    /// The screen under the panel comes back: its focus and its full screen.
    Back { focus: Option<Focus>, view: Option<usize> },
    /// `path` is the most recent file (FIND-4).
    Recent(PathBuf),
}

impl Find {
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Open { seed, back, patterns, roots } => {
                self.back = Some(back);
                self.query.set(&seed);
                (self.mode, self.files, self.hits, self.id_patterns) = (FindMode::Docs, None, Vec::new(), patterns);
                self.forget_meta();
                let mut out = vec![Out::Cmd(FindCmd::Walk(roots))];
                out.extend(self.run());
                out
            }
            Msg::Close => {
                let (focus, view) = self.back.take().map_or((None, None), |(f, v)| (Some(f), v));
                self.seq += 1;
                (self.files, self.hits, self.items, self.running) = (None, Vec::new(), Vec::new(), false);
                self.forget_meta();
                vec![Out::Back { focus, view }, Out::Cmd(FindCmd::Stop { seq: self.seq }), Out::Preview]
            }
            Msg::Mode { back } => {
                (self.mode, self.sel) = (self.mode.step(back), 0);
                vec![Out::List]
            }
            Msg::Move { down } => {
                let last = self.items.len().saturating_sub(1);
                self.sel = if down { (self.sel + 1).min(last) } else { self.sel.saturating_sub(1) };
                vec![Out::Preview]
            }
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
        self.seq += 1;
        self.hits.clear();
        self.mark = ask.as_ref().and_then(Ask::mark);
        (self.running, self.sel) = (ask.is_some(), 0);
        let seq = self.seq;
        let cmd = match ask {
            Some(ask) => FindCmd::Search { seq, ask },
            None => FindCmd::Stop { seq },
        };
        vec![Out::Cmd(cmd), Out::List]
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
