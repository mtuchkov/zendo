//! The tabs of the note pane of each agent session (TABS-3; docs/zendo/panes/tabs.md): the docs
//! group holds them. A message of the tabs of one session goes to its tabs; the tabs of the saved
//! state replace them at the start (TABS-13), a rename in zendo changes the tabs of the sessions
//! whose checkout holds the file (TABS-14), and the answer whose files the tabs of a session show
//! goes to that session (TABS-21, TABS-22).
use super::{Msg, News, Out, SessionMsg, Tabs};
use std::collections::BTreeMap;

/// The tabs of each agent session that has some.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sessions {
    tabs: BTreeMap<usize, Tabs>,
}

impl Sessions {
    /// The message changes the tabs of its sessions; the tabs of one session tell what changed,
    /// with the session.
    pub fn update(&mut self, msg: Msg) -> Vec<(usize, Out)> {
        match msg {
            Msg::Of { session, msg } => {
                vec![(session, self.tabs.entry(session).or_default().update(msg))]
            }
            Msg::Loaded(saved) => {
                self.tabs = saved
                    .iter()
                    .map(|(session, tabs)| (*session, tabs.into()))
                    .collect();
                Vec::new()
            }
            Msg::Renamed { old, new, sessions } => {
                let named = self
                    .tabs
                    .iter_mut()
                    .filter(|(session, _)| sessions.contains(session));
                named.for_each(|(_, tabs)| {
                    drop(tabs.update(SessionMsg::Rename {
                        old: old.clone(),
                        new: new.clone(),
                    }))
                });
                Vec::new()
            }
            Msg::News(News::Whose {
                session,
                ticket,
                files,
                facts,
                rules,
            }) => {
                let found = super::whose::Msg::Found {
                    ticket,
                    files,
                    facts,
                    rules,
                };
                self.tabs
                    .get_mut(&session)
                    .map(|tabs| (session, tabs.update(SessionMsg::Whose(found))))
                    .into_iter()
                    .collect()
            }
        }
    }

    /// The tabs of agent session `session`, when it has some.
    pub fn of(&self, session: usize) -> Option<&Tabs> {
        self.tabs.get(&session)
    }

    /// The tabs of each agent session.
    pub fn all(&self) -> impl Iterator<Item = (usize, &Tabs)> {
        self.tabs.iter().map(|(session, tabs)| (*session, tabs))
    }
}

#[cfg(test)]
#[path = "tabs_sessions_tests.rs"]
mod tests;
