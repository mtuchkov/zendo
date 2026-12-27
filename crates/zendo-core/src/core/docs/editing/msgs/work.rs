//! The messages of the work that the root and the runtime send, built here so that they
//! name no message of a child of the group (COMP-5, step S6). Each one is written by hand: the
//! search of the code sees a function as an item, not one that a macro writes.
use crate::core::docs::editing::Msg;
use crate::core::docs::editing::work;
use std::path::PathBuf;

impl Msg {
    /// The pane opens or closes, at its top; it closes.
    pub(in crate::core::docs) fn work_toggle() -> Msg {
        Msg::Work(work::Msg::Toggle)
    }

    /// The message `Close` of the work.
    pub(in crate::core::docs) fn work_close() -> Msg {
        Msg::Work(work::Msg::Close)
    }

    /// Scroll by `n` rows; to the top; to the bottom.
    pub(in crate::core::docs) fn work_scroll(up: bool, n: usize) -> Msg {
        Msg::Work(work::Msg::Scroll { up, n })
    }

    /// The message `Top` of the work.
    pub(in crate::core::docs) fn work_top() -> Msg {
        Msg::Work(work::Msg::Top)
    }

    /// The message `Bottom` of the work.
    pub(in crate::core::docs) fn work_bottom() -> Msg {
        Msg::Work(work::Msg::Bottom)
    }

    /// The screen shows the delta: `max` is the last first row of its text, and the scroll stays
    /// in the text.
    pub(in crate::core::docs) fn work_fit(n: usize) -> Msg {
        Msg::Work(work::Msg::Fit(n))
    }

    /// The next base: the base of the worktree, the last visit, git HEAD, `main` or `origin/main`
    /// (WORK-6).
    pub(in crate::core::docs) fn work_switch_base() -> Msg {
        Msg::Work(work::Msg::SwitchBase)
    }

    /// The user chose another base of a worktree (WORK-16).
    pub(in crate::core::docs) fn work_base_moved() -> Msg {
        Msg::Work(work::Msg::BaseMoved)
    }

    /// Ask for the text of `rel` at the base, in the repository `root` with the base of the
    /// worktree `chosen` that the user chose for the checkout of the file, when it was not asked
    /// yet; ask again after a look (WORK-14).
    pub(in crate::core::docs) fn work_ask_head(
        rel: String,
        root: PathBuf,
        chosen: Option<String>,
    ) -> Msg {
        Msg::Work(work::Msg::AskHead { rel, root, chosen })
    }

    /// The message `HeadAgain` of the work.
    pub(in crate::core::docs) fn work_head_again() -> Msg {
        Msg::Work(work::Msg::HeadAgain)
    }

    /// Whether the diff of the document `path` with the input `key`, at `width`, needs an ask: the
    /// work tells its parent, which makes the ask (ASYNC-4, VIEW-4).
    pub(in crate::core::docs) fn work_want_diff(path: PathBuf, key: u64, width: usize) -> Msg {
        Msg::Work(work::Msg::WantDiff { path, key, width })
    }

    /// Which document the visit that counts is of, for the recaps of the notes worked on (WORK-1).
    pub(in crate::core::docs) fn work_counted_visit() -> Msg {
        Msg::Work(work::Msg::CountedVisit)
    }

    /// Scrolls and clicks on the document; an edit.
    pub(in crate::core::docs) fn work_interact(u32: u32) -> Msg {
        Msg::Work(work::Msg::Interact(u32))
    }

    /// The message `Edited` of the work.
    pub(in crate::core::docs) fn work_edited() -> Msg {
        Msg::Work(work::Msg::Edited)
    }

    /// A visit of `path` starts; the visit ends; the file of the visit moved.
    pub(in crate::core::docs) fn work_start_visit(path: Option<PathBuf>) -> Msg {
        Msg::Work(work::Msg::StartVisit(path))
    }

    /// The message `EndVisit` of the work.
    pub(in crate::core::docs) fn work_end_visit() -> Msg {
        Msg::Work(work::Msg::EndVisit)
    }

    /// The visit follows the note on screen, `here`: the same note keeps its visit; another one
    /// ends it, which tells what counted, and starts a new one (WORK-1).
    pub(in crate::core::docs) fn work_follow(path: Option<PathBuf>) -> Msg {
        Msg::Work(work::Msg::Follow(path))
    }

    /// The heads of the notes show these recaps, each a text at a width: the model lays the rows of
    /// each that it has not laid (S81-121).
    pub(in crate::core::docs) fn work_lay_recaps(wanted: Vec<(String, usize)>) -> Msg {
        Msg::Work(work::Msg::LayRecaps(wanted))
    }

    /// The diff of the delta pane goes into the cache of the view (ASYNC-4).
    /// The ask has the input `key` of `path` at `width`, with the base `old` named `label` and
    /// the text of the note `new`.
    pub(in crate::core::docs) fn work_ask_diff(
        (key, path, width): (u64, PathBuf, usize),
        label: String,
        old: String,
        new: String,
    ) -> Msg {
        Msg::Work(work::Msg::ask_diff((key, path, width), label, old, new))
    }

    /// The text of the changes of the note, for the chat (WORK-8).
    /// The changes of the note `rel` from `old`, named `label`, to `new`.
    pub(in crate::core::docs) fn work_ask_changes(
        label: String,
        rel: String,
        old: String,
        new: String,
    ) -> Msg {
        Msg::Work(work::Msg::ask_changes(label, rel, old, new))
    }
}
