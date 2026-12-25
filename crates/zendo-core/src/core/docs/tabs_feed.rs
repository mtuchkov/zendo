//! What the docs group gives the tabs of the agent sessions and takes from them (TABS-3;
//! docs/zendo/panes/tabs.md, ADR 0048): the group holds the tabs of each session, routes each
//! message of the tabs to the tabs of its sessions, and what the tabs of one session tell goes to
//! the root with the session. The tabs of the saved state replace them at the start (TABS-13), a
//! rename in zendo changes the tabs of the sessions whose checkout holds the file (TABS-14), and
//! the answer whose files the tabs of a session show goes to that session (TABS-21, TABS-22).
use super::{Cmd, Docs, Out};
use crate::core::docs::tabs::{self, SessionMsg, Tabs};
use std::collections::BTreeMap;

impl Docs {
    /// A message of the tabs of the agent sessions, with what the tabs of each session tell.
    pub(super) fn tabs_update(&mut self, msg: tabs::Msg) -> Vec<Out> {
        route(&mut self.tabs, msg)
            .into_iter()
            .flat_map(|(session, out)| tabs_said(session, out))
            .collect()
    }
}

/// The message changes the tabs of its sessions; the tabs of one session tell what changed, with
/// the session.
fn route(sessions: &mut BTreeMap<usize, Tabs>, msg: tabs::Msg) -> Vec<(usize, tabs::Out)> {
    match msg {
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

/// What the tabs of agent session `session` tell: a question goes on as a command of the group,
/// after the cancel of the question that it makes old (TABS-21, TICKET-6).
fn tabs_said(session: usize, out: tabs::Out) -> Vec<Out> {
    match out {
        tabs::Out::Ask { ask, replaced } => replaced
            .map(|ticket| Out::TabsCancel { session, ticket })
            .into_iter()
            .chain([Out::Do(Cmd::Tabs { session, ask })])
            .collect(),
        out => vec![Out::Tabs(out)],
    }
}

#[cfg(test)]
#[path = "tabs_feed_tests.rs"]
mod tests;
