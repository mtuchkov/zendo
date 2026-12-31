//! The messages of the tabs that the root and the runtime send, built here so that they
//! name no message of a child of the group (COMP-5, step S6). Each one is written by hand: the
//! search of the code sees a function as an item, not one that a macro writes.
use crate::core::docs::editing::Msg;
use crate::core::docs::editing::tabs;
use crate::core::docs::editing::tabs::SessionMsg;
use crate::core::docs::editing::tabs::saved;
use crate::core::shared::state::LastDoc;
use crate::core::shared::tab_row::Files;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

/// A message of the tabs of agent session `session`; a session with no tabs gets them.
fn of(session: usize, msg: SessionMsg) -> Msg {
    Msg::Tabs(tabs::Msg::Of { session, msg })
}

impl Msg {
    /// The place `doc` of the document on the screen goes into the active tab of agent session
    /// `session` when that tab holds the document (TABS-24, TABS-25).
    pub(in crate::core::docs) fn tab_place(session: usize, doc: LastDoc) -> Msg {
        of(session, SessionMsg::Place(doc))
    }

    /// A delete in zendo of the file or the folder `key`: the tabs of the sessions `sessions` close
    /// its tabs (TABS-33).
    pub(in crate::core::docs) fn tabs_deleted(key: String, sessions: Vec<usize>) -> Msg {
        Msg::Tabs(tabs::Msg::Deleted { key, sessions })
    }

    /// Ask which file each of `tabs` of agent session `session` holds (TABS-29).
    pub(in crate::core::docs) fn tabs_ask_files(
        session: usize,
        tabs: Vec<(String, PathBuf)>,
    ) -> Msg {
        of(session, SessionMsg::AskFiles(tabs))
    }

    /// The open of the active tab of agent session `session` named a place (TABS-2).
    pub(in crate::core::docs) fn tab_named(session: usize) -> Msg {
        of(session, SessionMsg::Named)
    }

    /// The user leaves the active tab of agent session `session` (TABS-11, TABS-25).
    pub(in crate::core::docs) fn tab_leave(session: usize) -> Msg {
        Msg::Tabs(tabs::Msg::Leave { session })
    }

    /// A link opens the document `key` in agent session `session`: its tab is active, else a new
    /// tab right of the active one; the limit closes no tab of `unsaved` (TABS-1, TABS-2,
    /// TABS-17).
    pub(in crate::core::docs) fn tab_open(
        session: usize,
        path: String,
        unsaved: BTreeSet<String>,
    ) -> Msg {
        of(session, SessionMsg::Open { path, unsaved })
    }

    /// The tab `i` of agent session `session` is active (TABS-8, TABS-18).
    pub(in crate::core::docs) fn tab_show(session: usize, i: usize) -> Msg {
        of(session, SessionMsg::Show(i))
    }

    /// The next tab of agent session `session` for 1, the previous for -1, around the ends
    /// (TABS-8).
    pub(in crate::core::docs) fn tab_step(session: usize, by: isize) -> Msg {
        of(session, SessionMsg::Step(by))
    }

    /// The active tab of agent session `session` closes (TABS-9).
    pub(in crate::core::docs) fn tab_close(session: usize) -> Msg {
        of(session, SessionMsg::Close)
    }

    /// The tab `i` of agent session `session` closes (TABS-20).
    pub(in crate::core::docs) fn tab_close_at(session: usize, i: usize) -> Msg {
        of(session, SessionMsg::CloseAt(i))
    }

    /// A move of the history of agent session `session` from the place `from` to the place `to`,
    /// with the back button at the line `landed` (HIST-2, JUMP-1).
    pub(in crate::core::docs) fn tab_move(
        session: usize,
        from: Option<LastDoc>,
        to: LastDoc,
        landed: Option<u32>,
    ) -> Msg {
        of(session, SessionMsg::Move { from, to, landed })
    }

    /// Back, or forward, in the history of agent session `session`, from the place `here`, past
    /// the documents of `gone` (HIST-3, HIST-7).
    pub(in crate::core::docs) fn tab_go(
        session: usize,
        forward: bool,
        here: Option<LastDoc>,
        gone: BTreeSet<String>,
    ) -> Msg {
        of(
            session,
            SessionMsg::Go {
                forward,
                here,
                gone,
            },
        )
    }

    /// The tabs of agent session `session` show the files `files` now: a question whose files
    /// they are, unless the latest one named them (TABS-21, TABS-22).
    pub(in crate::core::docs) fn tabs_follow(session: usize, files: Files) -> Msg {
        Msg::Tabs(tabs::Msg::follow(session, files))
    }

    /// The note pane shows the document `path` of agent session `session`: the active tab takes
    /// its place when it holds that document (TABS-24, TABS-25).
    pub(in crate::core::docs) fn tab_shown(session: usize, path: String) -> Msg {
        Msg::Tabs(tabs::Msg::Shown { session, path })
    }

    /// The user opens the document `path` in agent session `session`: its tab, else a new tab
    /// (TABS-1, TABS-2).
    pub(in crate::core::docs) fn tab_of_open(
        session: usize,
        path: String,
        unsaved: BTreeSet<String>,
    ) -> Msg {
        of(session, SessionMsg::OfOpen { path, unsaved })
    }

    /// The tabs of the saved state replace the tabs of each session, at the start; `last` has the
    /// last documents that the state file of an older zendo keeps apart (TABS-13, FILES-50).
    pub(in crate::core::docs) fn tabs_loaded(
        saved: BTreeMap<usize, saved::Saved>,
        last: BTreeMap<usize, LastDoc>,
    ) -> Msg {
        Msg::Tabs(tabs::Msg::Loaded { saved, last })
    }

    /// A rename or a move in zendo: the tabs of the sessions `sessions`, whose checkout holds the
    /// file, follow it (TABS-14).
    pub(in crate::core::docs) fn tabs_renamed(
        old: String,
        new: String,
        sessions: Vec<usize>,
    ) -> Msg {
        Msg::Tabs(tabs::Msg::Renamed { old, new, sessions })
    }
}
