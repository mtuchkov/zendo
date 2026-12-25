//! The messages of the tabs that the root and the runtime send, built here so that they
//! name no message of a child of the group (COMP-5, step S6). Each one is written by hand: the
//! graph of the app sees a function as an item, not one that a macro writes.
use crate::core::docs::Msg;
use crate::core::docs::tabs;
use crate::core::docs::tabs::SessionMsg;
use crate::core::docs::tabs::saved;
use std::collections::BTreeMap;

impl Msg {
    /// A message of the tabs of agent session `session`; a session with no tabs gets them.
    pub fn tabs_of(session: usize, msg: SessionMsg) -> Msg {
        Msg::Tabs(tabs::Msg::Of { session, msg })
    }

    /// The tabs of the saved state replace the tabs of each session, at the start (TABS-13).
    pub fn tabs_loaded(saved: BTreeMap<usize, saved::Saved>) -> Msg {
        Msg::Tabs(tabs::Msg::Loaded(saved))
    }

    /// A rename or a move in zendo: the tabs of the sessions `sessions`, whose checkout holds the
    /// file, follow it (TABS-14).
    pub fn tabs_renamed(old: String, new: String, sessions: Vec<usize>) -> Msg {
        Msg::Tabs(tabs::Msg::Renamed { old, new, sessions })
    }
}
