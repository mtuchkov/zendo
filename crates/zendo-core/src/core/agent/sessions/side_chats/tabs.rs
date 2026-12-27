//! The tabs of the side chats: a new one, its show, the step between the tabs and the close
//! (ASIDE-8, ASIDE-11, ASIDE-19, ASIDE-22, FORK-1, FORK-5, FORK-8).
use super::{MOST, Out, Side, SideChats};
use crate::core::shared::SESSIONS;
use crate::core::shared::agent::{fork_key, side_key};
use crate::text::session_ids as ids;
use std::iter;

impl SideChats {
    /// A new tab of agent session `s`; none when the session has `MOST` of its kind.
    fn add(&mut self, s: usize, side: Side, show: bool) -> Option<Out> {
        let s = s.min(SESSIONS - 1);
        if self.of[s]
            .iter()
            .filter(|x| x.fork.is_some() == side.fork.is_some())
            .count()
            >= MOST
        {
            return Some(Out::Full);
        }
        self.inputs += 1;
        let (key, input) = (side.key.clone(), SESSIONS + self.inputs);
        self.of[s].push(Side { input, ..side });
        if show {
            self.shown[s] = Some(key.clone());
        }
        Some(Out::Opened { key, input })
    }

    pub(super) fn open(&mut self, s: usize) -> Option<Out> {
        let s = s.min(SESSIONS - 1);
        let n = self.last[s] + 1;
        let out = self.add(
            s,
            Side {
                key: side_key(s, n),
                n,
                ..Side::default()
            },
            true,
        );
        if matches!(out, Some(Out::Opened { .. })) {
            self.last[s] = n;
        }
        out
    }

    pub(super) fn open_fork(&mut self, s: usize, id: usize, show: bool) -> Option<Out> {
        let n = ids::fork_of(id).map_or(0, |(_, n)| n);
        self.add(
            s,
            Side {
                key: fork_key(id),
                n,
                fork: Some(id),
                ..Side::default()
            },
            show,
        )
    }

    pub(super) fn show(&mut self, s: usize, key: Option<String>) -> Option<Out> {
        let s = s.min(SESSIONS - 1);
        self.shown[s] = key.filter(|k| self.of[s].iter().any(|x| &x.key == k));
        None
    }

    /// The thread is the first tab (ASIDE-11).
    pub(super) fn step(&mut self, s: usize, back: bool) -> Option<Out> {
        let s = s.min(SESSIONS - 1);
        let keys: Vec<Option<String>> = iter::once(None)
            .chain(self.of[s].iter().map(|x| Some(x.key.clone())))
            .collect();
        let at = keys
            .iter()
            .position(|k| k.as_deref() == self.shown[s].as_deref())
            .unwrap_or(0);
        let n = keys.len();
        self.shown[s] = keys[if back { (at + n - 1) % n } else { (at + 1) % n }].clone();
        None
    }

    pub(super) fn close(&mut self, key: &str) -> Option<Side> {
        let s = self.session_of(key)?;
        let i = self.of[s].iter().position(|x| x.key == key)?;
        if self.shown[s].as_deref() == Some(key) {
            self.shown[s] = None;
        }
        Some(self.of[s].remove(i))
    }
}
