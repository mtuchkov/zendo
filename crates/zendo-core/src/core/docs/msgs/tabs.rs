//! The messages of the tabs that the root and the runtime send, built here so that they
//! name no message of a child of the group (COMP-5, step S6). Each one is written by hand: the
//! search of the code sees a function as an item, not one that a macro writes.
use crate::core::docs::{Msg, editing};
use crate::core::shared::saved_tabs::Saved;
use crate::core::shared::state::LastDoc;
use crate::core::shared::tab_row::Files;
use std::collections::{BTreeMap, BTreeSet};

impl Msg {
    /// The place `doc` of the document on the screen goes into the active tab of agent session
    /// `session` when that tab holds the document (TABS-24, TABS-25).
    pub fn tab_place(session: usize, doc: LastDoc) -> Msg {
        Msg::Editing(editing::Msg::tab_place(session, doc))
    }

    /// A link opens the document `key` in agent session `session`: its tab is active, else a new
    /// tab right of the active one (TABS-1, TABS-2, TABS-17).
    pub fn tab_open(session: usize, key: String) -> Msg {
        Msg::Editing(editing::Msg::tab_open(session, key))
    }

    /// The tab `i` of agent session `session` is active (TABS-8, TABS-18).
    pub fn tab_show(session: usize, i: usize) -> Msg {
        Msg::Editing(editing::Msg::tab_show(session, i))
    }

    /// The next tab of agent session `session` for 1, the previous for -1, around the ends
    /// (TABS-8).
    pub fn tab_step(session: usize, by: isize) -> Msg {
        Msg::Editing(editing::Msg::tab_step(session, by))
    }

    /// The active tab of agent session `session` closes (TABS-9).
    pub fn tab_close(session: usize) -> Msg {
        Msg::Editing(editing::Msg::tab_close(session))
    }

    /// The tab `i` of agent session `session` closes (TABS-20).
    pub fn tab_close_at(session: usize, i: usize) -> Msg {
        Msg::Editing(editing::Msg::tab_close_at(session, i))
    }

    /// A move of the history of agent session `session` from the place `from` to the place `to`,
    /// with the back button at the line `landed` (HIST-2, JUMP-1).
    pub fn tab_move(
        session: usize,
        from: Option<LastDoc>,
        to: LastDoc,
        landed: Option<u32>,
    ) -> Msg {
        Msg::Editing(editing::Msg::tab_move(session, from, to, landed))
    }

    /// Back, or forward, in the history of agent session `session`, from the place `here`, past
    /// the documents of `gone` (HIST-3, HIST-7).
    pub fn tab_go(
        session: usize,
        forward: bool,
        here: Option<LastDoc>,
        gone: BTreeSet<String>,
    ) -> Msg {
        Msg::Editing(editing::Msg::tab_go(session, forward, here, gone))
    }

    /// The tabs of agent session `session` show the files `files` now: a question whose files
    /// they are, unless the latest one named them (TABS-21, TABS-22).
    pub fn tabs_follow(session: usize, files: Files) -> Msg {
        Msg::Editing(editing::Msg::tabs_follow(session, files))
    }

    /// The note pane shows the document `path` of agent session `session`: the active tab takes
    /// its place when it holds that document (TABS-24, TABS-25).
    pub(in crate::core::docs) fn tab_shown(session: usize, path: String) -> Msg {
        Msg::Editing(editing::Msg::tab_shown(session, path))
    }

    /// A delete in zendo of the file or the folder `key`: the tabs of the sessions `sessions`, whose
    /// checkout holds it, close its tabs (TABS-33).
    pub fn tabs_deleted(key: String, sessions: Vec<usize>) -> Msg {
        Msg::Editing(editing::Msg::tabs_deleted(key, sessions))
    }

    /// The tab `key` of agent session `session` holds the file `file`, as the runtime told it: a tab
    /// of another path that holds the same file takes its place (TABS-29).
    pub fn tab_file(session: usize, key: String, file: Option<String>) -> Msg {
        Msg::Editing(editing::Msg::tab_file(session, key, file))
    }

    /// The tabs of agent session `session` whose text is not saved now: no limit closes them
    /// (TABS-17).
    pub fn tabs_unsaved(session: usize, paths: BTreeSet<String>) -> Msg {
        Msg::Editing(editing::Msg::tabs_unsaved(session, paths))
    }

    /// The user leaves the active tab of agent session `session` in write mode: it comes back in
    /// write mode (TABS-11, TABS-25).
    pub fn tab_left_writing(session: usize) -> Msg {
        Msg::Editing(editing::Msg::tab_left_writing(session))
    }

    /// The user opens the document `path` in agent session `session`: its tab, else a new tab
    /// (TABS-1, TABS-2).
    pub fn tab_of_open(session: usize, path: String) -> Msg {
        Msg::Editing(editing::Msg::tab_of_open(session, path))
    }

    /// The tabs of the saved state replace the tabs of each session, at the start (TABS-13).
    pub fn tabs_loaded(saved: BTreeMap<usize, Saved>) -> Msg {
        Msg::Editing(editing::Msg::tabs_loaded(saved))
    }

    /// A rename or a move in zendo: the tabs of the sessions `sessions`, whose checkout holds the
    /// file, follow it (TABS-14).
    pub fn tabs_renamed(old: String, new: String, sessions: Vec<usize>) -> Msg {
        Msg::Editing(editing::Msg::tabs_renamed(old, new, sessions))
    }
}
