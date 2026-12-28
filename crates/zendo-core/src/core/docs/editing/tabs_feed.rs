//! What the editing group gives the tabs of the agent sessions and takes from them (TABS-3;
//! docs/zendo/panes/tabs.md, ADR 0048): the group holds the tabs of each session, routes each
//! message of the tabs to the tabs of its sessions, and what the tabs of one session tell goes to
//! the docs group with the session. The tabs of the saved state replace them at the start
//! (TABS-13), a rename in zendo changes the tabs of the sessions whose checkout holds the file
//! (TABS-14), and the answer whose files the tabs of a session show goes to that session (TABS-21,
//! TABS-22).
use super::tabs::{self, SessionMsg, Tabs};
use super::{Editing, Out};
use crate::core::shared::state::LastDoc;
use std::collections::BTreeMap;
use std::path::Path;

impl Editing {
    /// A message of the tabs of the agent sessions, with what the tabs of each session tell.
    pub(super) fn tabs_update(&mut self, msg: tabs::Msg, open: Option<&Path>) -> Vec<Out> {
        let msg = match msg {
            tabs::Msg::Shown { session, path } => return self.tab_shown(session, path, open),
            tabs::Msg::OfOpen { session, path } => return self.tab_of_open(session, path),
            msg => msg,
        };
        // The tabs of the saved state replace the tabs of each session, and their questions
        // (TICKET-7).
        let gone = matches!(msg, tabs::Msg::Loaded(_)).then(|| self.tabs_waiting());
        let gone = gone.into_iter().flatten();
        let gone = gone.map(|(session, ticket)| Out::TabsGone { session, ticket });
        let gone: Vec<Out> = gone.collect();
        let said = route(&mut self.tabs, msg).into_iter();
        let said = said.map(|(session, out)| Out::Tabs { session, out });
        gone.into_iter().chain(said).collect()
    }

    /// The note pane shows the document `path`: the active tab takes its place in read mode, with
    /// its place in the text and the other end of its selection, when it is the document of that
    /// tab; in write mode the place stays, and the tab is in write mode (TABS-24, TABS-25, DOC-4).
    fn tab_shown(&mut self, session: usize, path: String, open: Option<&Path>) -> Vec<Out> {
        let kept = self.tabs.get(&session).and_then(Tabs::active);
        let kept = kept.filter(|d| d.path == path).cloned();
        let mut doc = kept.unwrap_or(LastDoc {
            path,
            ..LastDoc::default()
        });
        doc.write = self.writing();
        if !doc.write {
            doc = LastDoc {
                anchor: self.read_anchor(),
                ..self.read_place(doc.path, open)
            };
        }
        let msg = SessionMsg::Place(doc);
        self.tabs_update(tabs::Msg::Of { session, msg }, open)
    }

    /// The user opens the document `path`: the tab that holds it becomes active, and the note pane
    /// goes to its place, else a new tab right of the active one holds it (TABS-1, TABS-2). A
    /// session with no tab gets its first tab when the document shows (`tab_shown`).
    fn tab_of_open(&mut self, session: usize, path: String) -> Vec<Out> {
        let tabs = self.tabs.get(&session).filter(|t| t.active().is_some());
        let active = tabs.and_then(Tabs::active).is_some_and(|d| d.path == path);
        if tabs.is_none() || active {
            return Vec::new();
        }
        let held = tabs.and_then(|t| t.docs().iter().position(|d| d.path == path));
        let place = held.and_then(|i| tabs.and_then(|t| t.docs().get(i)).cloned());
        let msg = held.map_or(SessionMsg::Open(path), SessionMsg::Show);
        let outs = self.tabs_update(tabs::Msg::Of { session, msg }, None);
        outs.into_iter().chain(place.map(Out::TabAt)).collect()
    }
}

/// The message changes the tabs of its sessions; the tabs of one session tell what changed, with
/// the session.
fn route(sessions: &mut BTreeMap<usize, Tabs>, msg: tabs::Msg) -> Vec<(usize, tabs::Out)> {
    match msg {
        // A question of the colors goes only to a session that has tabs (TABS-21).
        tabs::Msg::Of {
            session,
            msg: SessionMsg::Whose(_),
        } if !sessions.contains_key(&session) => Vec::new(),
        tabs::Msg::Of { session, msg } => {
            vec![(session, sessions.entry(session).or_default().update(msg))]
        }
        tabs::Msg::Loaded(saved) => {
            *sessions = saved
                .iter()
                .map(|(session, tabs)| (*session, tabs.into()))
                .collect();
            Vec::new()
        }
        tabs::Msg::Renamed {
            old,
            new,
            sessions: named,
        } => {
            let rename = || SessionMsg::Rename {
                old: old.clone(),
                new: new.clone(),
            };
            sessions
                .iter_mut()
                .filter(|(session, _)| named.contains(session))
                .for_each(|(_, tabs)| drop(tabs.update(rename())));
            Vec::new()
        }
        tabs::Msg::Deleted {
            key,
            sessions: named,
        } => sessions
            .iter_mut()
            .filter(|(session, _)| named.contains(session))
            .map(|(session, tabs)| (*session, tabs.update(SessionMsg::Delete(key.clone()))))
            .collect(),
        tabs::Msg::Shown { .. } | tabs::Msg::OfOpen { .. } => Vec::new(),
        tabs::Msg::News(news) => {
            let (session, msg) = tabs::for_session(news);
            sessions
                .get_mut(&session)
                .map(|tabs| (session, tabs.update(msg)))
                .into_iter()
                .collect()
        }
    }
}

#[cfg(test)]
#[path = "tabs_feed_tests.rs"]
mod tests;
