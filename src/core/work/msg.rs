//! The messages of the work on a document (COMP-1, COMP-4; docs/zendo/work.md): the pane opens,
//! scrolls and switches its base, the diff of the pane and the text of the base come from the
//! runtime, and a visit counts the scrolls, the clicks and the edits.
use super::{Base, Diffed, Work};
use crate::core::shared::Ticket;
use crate::core::shared::tree::base::{AtBase, Rev};
use crate::text::decor::{DeltaText, DiffAsk};
use std::path::{Path, PathBuf};

/// A message of the delta and the visit.
#[derive(Debug)]
pub enum Msg {
    /// The pane opens or closes, at its top; it closes.
    Toggle,
    Close,
    /// Scroll by `n` rows; to the top; to the bottom.
    Scroll {
        up: bool,
        n: usize,
    },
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
    /// Ask for the text of `rel` at the base, in the repository `root` with the base of the
    /// worktree `chosen` that the user chose for the checkout of the file, when it was not asked
    /// yet; ask again after a look (WORK-14).
    AskHead {
        rel: String,
        root: PathBuf,
        chosen: Option<String>,
    },
    HeadAgain,
    /// Ask for the diff of the input `ask`: the cache of the view has none for its key, and no ask
    /// runs (ASYNC-4, VIEW-4).
    AskDiff(Box<DiffAsk>),
    /// Whether the diff of the document `path` with the input `key`, at `width`, needs an ask: the
    /// work tells its parent, which makes the ask (ASYNC-4, VIEW-4).
    WantDiff {
        path: PathBuf,
        key: u64,
        width: usize,
    },
    /// Ask for the text of the changes of the note, for the chat (WORK-8).
    AskChanges(Box<DeltaText>),
    /// Which document the visit that counts is of, for the recaps of the notes worked on (WORK-1).
    CountedVisit,
    /// What the runtime tells the work.
    News(News),
    /// Scrolls and clicks on the document; an edit.
    Interact(u32),
    Edited,
    /// A visit of `path` starts; the visit ends; the file of the visit moved.
    StartVisit(Option<PathBuf>),
    EndVisit,
    /// The visit follows the note on screen: the parent ends the visit of the note that the user
    /// left, and starts one for the note on screen (WORK-1). A step of a test with no key
    /// (decision D3 of #188).
    SyncVisit,
    /// The visit follows the note on screen, `here`: the same note keeps its visit; another one ends
    /// it, which tells what counted, and starts a new one (WORK-1).
    Follow(Option<PathBuf>),
    VisitMoved {
        old: PathBuf,
        new: PathBuf,
    },
    /// The head of a note shows the recap `text` at `width`: the model lays its rows (S81-121).
    LayRecap {
        text: String,
        width: usize,
    },
}

/// What the runtime tells the work: the root gives it on through the docs group (COMP-6).
#[derive(Debug)]
pub enum News {
    /// A diff came into the cache of the view, which keeps the diffs with these keys.
    Diffed(Box<Diffed>, Vec<u64>),
    /// The diff of the input with this key failed (FAIL-1).
    DiffFailed(u64),
    /// The text `diff` of the changes of the note, against `label`, came (WORK-8).
    Told { label: String, diff: String },
    /// The text of `rel` at the base came for `ticket`; none inside: a new file, or why the base
    /// was not read (WORK-14, WORK-17).
    Read {
        rel: String,
        ticket: Ticket,
        read: Box<AtBase>,
    },
}

/// A command of the work, which the root gives to the runtime (COMP-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// The diff of the delta pane into the cache of the view (ASYNC-4).
    Diff(Box<DiffAsk>),
    /// The text of the changes of the note, for the chat (WORK-8).
    DeltaText(Box<DeltaText>),
    /// The text of `rel` in the repository `root` at the commit `rev`, for `ticket`; none: git
    /// HEAD (WORK-14).
    Read {
        rel: String,
        ticket: Ticket,
        root: PathBuf,
        rev: Option<Rev>,
    },
}

/// What the delta and the visit tell their parent.
#[derive(Debug)]
pub enum Out {
    /// The pane is open, or closed.
    Open(bool),
    /// A command for the runtime, in the order of the commands of the step.
    Do(Cmd),
    /// The read of the text at the base with this ticket is old: a new one replaced it, or the
    /// pane closed (TICKET-6, TICKET-7).
    Cancel(Ticket),
    /// A visit of `path` that counted as work ended, with its scrolls and clicks and whether it
    /// edited the document (WORK-1, WORK-4).
    Ended {
        path: PathBuf,
        interactions: u32,
        edited: bool,
    },
    /// The changes of the note against `label` came: the chat asks about them (WORK-8).
    Changes { label: String, diff: String },
    /// The note has no changes to ask about.
    NoChanges,
    /// Let the visit follow the note on screen (WORK-1).
    SyncVisit,
    /// The diff of the input `key` of `path`, at `width`, needs an ask: the cache has none, and no
    /// ask runs (ASYNC-4, VIEW-4).
    DiffWanted {
        path: PathBuf,
        key: u64,
        width: usize,
    },
    /// The document of the visit that counts as work, if any (WORK-1).
    CountedVisit(Option<PathBuf>),
}

/// The commit whose text the base `commit` reads: git HEAD (none), a branch, or the merge base of
/// HEAD and the base of the worktree `chosen` that the user chose for the checkout of the file
/// (WORK-6, WORK-14). A file of a worktree is read in its worktree, which shares the branches of
/// the repository.
fn rev(commit: Base, chosen: Option<String>) -> Option<Rev> {
    match commit {
        Base::Worktree => Some(Rev::MergeBase(chosen)),
        Base::Main => Some(Rev::Branch("main".into())),
        Base::OriginMain => Some(Rev::Branch("origin/main".into())),
        Base::LastVisit | Base::GitHead => None,
    }
}

impl Out {
    /// The visit that ended and counted.
    fn ended(visit: super::Visit) -> Out {
        Out::Ended {
            path: visit.path,
            interactions: visit.interactions,
            edited: visit.edited,
        }
    }
}

impl Work {
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        let out = match msg {
            Msg::Toggle => {
                let open = self.toggle_delta();
                let ended = if open { None } else { self.end_head() };
                return [Some(Out::Open(open)), ended.map(Out::Cancel)]
                    .into_iter()
                    .flatten()
                    .collect();
            }
            Msg::Close => {
                self.close_delta();
                self.end_head().map(Out::Cancel)
            }
            // A pane that is closed asks for no head (WORK-14).
            Msg::AskHead { .. } if !self.delta_open => None,
            Msg::AskHead { rel, root, chosen } => {
                let Some((ticket, replaced)) = self.ask_head(&rel) else {
                    return Vec::new();
                };
                let read = Cmd::Read {
                    rel,
                    ticket,
                    root,
                    rev: rev(self.base().commit(), chosen),
                };
                return replaced
                    .map(Out::Cancel)
                    .into_iter()
                    .chain([Out::Do(read)])
                    .collect();
            }
            Msg::AskDiff(ask) => {
                self.diff_ask(ask.key);
                Some(Out::Do(Cmd::Diff(ask)))
            }
            Msg::AskChanges(ask) => Some(Out::Do(Cmd::DeltaText(ask))),
            Msg::WantDiff { path, key, width } => self
                .diff_wanted(&path, key)
                .then_some(Out::DiffWanted { path, key, width }),
            Msg::CountedVisit => Some(Out::CountedVisit(
                self.counted_visit().map(Path::to_path_buf),
            )),
            Msg::News(news) => self.news(news),
            other => self.pane_update(other),
        };
        out.into_iter().collect()
    }

    /// The messages that move the pane and its base.
    fn pane_update(&mut self, msg: Msg) -> Option<Out> {
        match msg {
            Msg::Scroll { up, n } => self.scroll_delta(up, n),
            Msg::Fit(max) => {
                self.fit_delta(max);
            }
            Msg::Top => self.delta_top(),
            Msg::Bottom => self.delta_bottom(),
            Msg::SwitchBase => self.switch_base(),
            Msg::BaseMoved => self.base_moved(),
            Msg::HeadAgain => self.head_again(),
            other => return self.visit_update(other),
        }
        None
    }

    /// What the runtime told: a diff, the text of the changes, the text of a base.
    fn news(&mut self, news: News) -> Option<Out> {
        match news {
            News::Diffed(diffed, kept) => self.diff_came(*diffed, &kept),
            News::DiffFailed(key) => self.diff_failed(key),
            News::Told { diff, .. } if diff.trim().is_empty() => return Some(Out::NoChanges),
            News::Told { label, diff } => return Some(Out::Changes { label, diff }),
            News::Read { rel, ticket, read } => self.head_read(ticket, rel, *read),
        }
        None
    }

    /// The messages of the visit that counts, and of the recaps of the heads.
    fn visit_update(&mut self, msg: Msg) -> Option<Out> {
        match msg {
            Msg::Interact(n) => self.interact(n),
            Msg::Edited => self.mark_edited(),
            Msg::StartVisit(path) => self.start_visit(path),
            Msg::EndVisit => return self.take_visit().map(Out::ended),
            Msg::Follow(here) => return self.follow(here).map(Out::ended),
            Msg::VisitMoved { old, new } => self.visit_moved(&old, &new),
            Msg::SyncVisit => return Some(Out::SyncVisit),
            Msg::LayRecap { text, width } => self.lay_recap(&text, width),
            // The other messages are taken in `update` and `pane_update`.
            _ => {}
        }
        None
    }
}
