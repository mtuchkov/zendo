//! The delta pane and the visit that counts as a component (COMP-1, COMP-4; docs/zendo/work.md):
//! the pane opens, scrolls and switches its base, the text of the document in git HEAD comes, and
//! a visit counts the scrolls, the clicks and the edits. The parent reads the file, keeps the
//! visits in the state, and moves the focus (COMP-7).
use super::{Diffed, Work};
use crate::core::app::{Ticket, Visit};
use std::path::PathBuf;

/// A message of the delta and the visit.
#[derive(Clone, Debug)]
pub enum Msg {
    /// The pane opens or closes, at its top; it closes.
    Toggle,
    Close,
    /// Scroll by `n` rows; to the top; to the bottom.
    Scroll { up: bool, n: usize },
    Top,
    Bottom,
    /// The screen shows the delta: `max` is the last first row of its text, and the scroll stays
    /// in the text.
    Fit(usize),
    /// The next base: the base of the worktree, the last visit, git HEAD, `main` or `origin/main`
    /// (WORK-6).
    SwitchBase,
    /// The user chose another base of a worktree (WORK-16).
    BaseMoved,
    /// Ask for the text of `rel` in git HEAD, when it was not asked yet; ask again after a look.
    AskHead(String),
    HeadAgain,
    /// The text of `rel` in git HEAD came for `ticket`; none: a new file.
    HeadRead { ticket: Ticket, rel: String, read: crate::docs::tree::base::AtBase },
    /// The model asked for the diff of the input with this key; the diff came into the cache.
    AskedDiff(u64),
    /// A diff came; the cache of the view keeps the diffs with these keys. A diff failed.
    Diffed(Diffed, Vec<u64>),
    DiffFailed(u64),
    /// Scrolls and clicks on the document; an edit.
    Interact(u32),
    Edited,
    /// A visit of `path` starts; the visit ends; the file of the visit moved.
    StartVisit(Option<PathBuf>),
    EndVisit,
    VisitMoved { old: PathBuf, new: PathBuf },
    /// The head of a note shows the recap `text` at `width`: the model lays its rows (S81-121).
    LayRecap { text: String, width: usize },
}

/// What the delta and the visit tell their parent.
#[derive(Debug)]
pub enum Out {
    /// The pane is open, or closed.
    Open(bool),
    /// Read the text of `rel` in the commit `commit`, git HEAD or `main`, for `ticket`.
    Head { rel: String, ticket: Ticket, commit: super::Base },
    /// The read of the text in git HEAD with this ticket is old: a new one replaced it, or the
    /// pane closed (TICKET-6, TICKET-7).
    Cancel(Ticket),
    /// The visit ended.
    Ended(Visit),
}

impl Work {
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        let out = match msg {
            Msg::Toggle => {
                let open = self.toggle_delta();
                let ended = if open { None } else { self.end_head() };
                return [Some(Out::Open(open)), ended.map(Out::Cancel)].into_iter().flatten().collect();
            }
            Msg::Close => {
                self.close_delta();
                self.end_head().map(Out::Cancel)
            }
            Msg::Scroll { up, n } => {
                self.scroll_delta(up, n);
                None
            }
            Msg::Fit(max) => {
                self.fit_delta(max);
                None
            }
            Msg::Top => {
                self.delta_top();
                None
            }
            Msg::Bottom => {
                self.delta_bottom();
                None
            }
            Msg::SwitchBase => {
                self.switch_base();
                None
            }
            Msg::BaseMoved => {
                self.base_moved();
                None
            }
            Msg::AskHead(rel) => {
                let Some((ticket, replaced)) = self.ask_head(&rel) else { return Vec::new() };
                return replaced.map(Out::Cancel).into_iter().chain([Out::Head { rel, ticket, commit: self.base().commit() }]).collect();
            }
            Msg::HeadAgain => {
                self.head_again();
                None
            }
            Msg::HeadRead { ticket, rel, read } => {
                self.head_read(ticket, rel, read);
                None
            }
            Msg::AskedDiff(key) => {
                self.diff_ask(key);
                None
            }
            Msg::Diffed(diffed, kept) => {
                self.diff_came(diffed, &kept);
                None
            }
            Msg::DiffFailed(key) => {
                self.diff_failed(key);
                None
            }
            other => self.visit_update(other),
        };
        out.into_iter().collect()
    }

    /// The messages of the visit that counts, and of the recaps of the heads.
    fn visit_update(&mut self, msg: Msg) -> Option<Out> {
        match msg {
            Msg::Interact(n) => self.interact(n),
            Msg::Edited => self.mark_edited(),
            Msg::StartVisit(path) => self.start_visit(path),
            Msg::EndVisit => return self.take_visit().map(Out::Ended),
            Msg::VisitMoved { old, new } => self.visit_moved(&old, &new),
            Msg::LayRecap { text, width } => self.lay_recap(&text, width),
            // The messages of the delta pane are taken in `update`.
            _ => {}
        }
        None
    }
}

#[cfg(test)]
#[path = "work_msg_tests.rs"]
mod tests;
