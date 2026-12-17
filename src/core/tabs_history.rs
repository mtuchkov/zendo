//! The navigation history of one agent session (docs/zendo/panes/history.md): the places that the
//! user went to through documents, notes and code, in order, and the current one. A move adds the
//! place that the user leaves and the place where the user lands; back and forward walk the list.
//! The tabs of the session hold it, and the state file keeps it with them (HIST-6).
use super::saved::{History as Saved, Visit};
use crate::core::shared::renamed;
use crate::core::shared::state::LastDoc;

/// The most places of a history (HIST-6).
pub const MAX_PLACES: usize = 100;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct History {
    places: Vec<Visit>,
    /// The index of the current place; 0 while the history is empty.
    at: usize,
}

/// A step back or forward: the place where it goes, if any, and the documents that are gone, whose
/// places went out of the history on the way (HIST-3, HIST-7).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Went {
    pub to: Option<Visit>,
    pub gone: Vec<String>,
}

impl From<&Saved> for History {
    fn from(saved: &Saved) -> History {
        let mut places = saved.places.clone();
        // A state file of an older zendo, or one written by hand, can hold more places: the oldest
        // go, and the current place stays the same place.
        let drained = places.len().saturating_sub(MAX_PLACES);
        places.drain(..drained);
        let at = saved
            .at
            .saturating_sub(drained)
            .min(places.len().saturating_sub(1));
        History { places, at }
    }
}

impl History {
    /// The history as the state file keeps it (HIST-6).
    pub fn saved(&self) -> Saved {
        Saved {
            places: self.places.clone(),
            at: self.at,
        }
    }

    /// The places, the first first, and the index of the current one.
    pub fn places(&self) -> (&[Visit], usize) {
        (&self.places, self.at)
    }

    /// A move from the place `from` that the user leaves to the place `to`, where the button stands
    /// at the line `landed`: the places after the current one go (HIST-4), the place that the user
    /// leaves takes the place of the current one where it is in the same document, and the oldest
    /// places go past `MAX_PLACES` (HIST-2, HIST-6).
    pub(super) fn moved(&mut self, from: Option<LastDoc>, to: LastDoc, landed: Option<u32>) {
        self.places.truncate(self.at + 1);
        if let Some(from) = from {
            match self.places.last_mut() {
                Some(v) if v.place.path == from.path => v.place = from,
                _ => self.places.push(Visit {
                    place: from,
                    landed: None,
                }),
            }
        }
        self.places.push(Visit { place: to, landed });
        self.places
            .drain(..self.places.len().saturating_sub(MAX_PLACES));
        self.at = self.places.len() - 1;
    }

    /// Back for `forward` false, else forward, from the place `here` where the user is: the current
    /// place keeps `here` where it is in the same document, so that forward comes back to it
    /// (HIST-3). The places of a document that `gone` names go, and the step goes on past them
    /// (HIST-7).
    pub(super) fn step(
        &mut self,
        forward: bool,
        here: Option<&LastDoc>,
        gone: impl Fn(&str) -> bool,
    ) -> Went {
        if let (Some(here), Some(v)) = (here, self.places.get_mut(self.at))
            && v.place.path == here.path
        {
            v.place = here.clone();
        }
        let order: Vec<usize> = if forward {
            (self.at + 1..self.places.len()).collect()
        } else {
            (0..self.at).rev().collect()
        };
        let target = order
            .iter()
            .copied()
            .find(|i| !gone(&self.places[*i].place.path));
        let mut went = Went::default();
        for i in order.into_iter().take_while(|i| Some(*i) != target) {
            let path = &self.places[i].place.path;
            if !went.gone.contains(path) {
                went.gone.push(path.clone());
            }
        }
        // The place that stays current: the target, else the current place, else the place that
        // comes after it.
        let kept = target.or(Some(self.at).filter(|i| {
            self.places
                .get(*i)
                .is_some_and(|v| !went.gone.contains(&v.place.path))
        }));
        let before = |end: usize| {
            self.places[..end]
                .iter()
                .filter(|v| !went.gone.contains(&v.place.path))
                .count()
        };
        let at = kept.map_or_else(|| before(self.at.min(self.places.len())), before);
        self.places.retain(|v| !went.gone.contains(&v.place.path));
        self.at = at.min(self.places.len().saturating_sub(1));
        // Where the current place went, the step goes to the place that takes its index.
        if target.is_some() || kept.is_none() && !self.places.is_empty() {
            went.to = self.places.get(self.at).cloned();
        }
        went
    }

    /// The line, from 1, where the last move into the document `path` landed, while that place is
    /// the current one and a place is before it: the back button stands there (JUMP-1, JUMP-4).
    pub fn landing(&self, path: &str) -> Option<u32> {
        self.places
            .get(self.at)
            .filter(|v| self.at > 0 && v.place.path == path)
            .and_then(|v| v.landed)
    }

    /// A rename or a move in zendo, of a file or of a folder that holds it (HIST-8).
    pub(super) fn rename(&mut self, old: &str, new: &str) {
        self.places
            .iter_mut()
            .for_each(|v| v.place.path = renamed(&v.place.path, old, new));
    }
}

#[cfg(test)]
#[path = "tabs_history_tests.rs"]
mod tests;
