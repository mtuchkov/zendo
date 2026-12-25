//! What the service tells the terminals: the facts of the slots, the snapshots of the screens, and
//! the sessions that ended or finished since the last look.
use super::{Slot, Terminals};
use crate::core::shared::session::{Message, News, SLOTS, Snap};
use std::mem;

impl Terminals {
    /// The service told what is new: the facts of each slot. A screen stays until its next
    /// snapshot; the screen of a program that ended goes.
    pub(in crate::core::agent::sessions::terms_io) fn news(&mut self, news: News) {
        for (n, fact) in news.facts.into_iter().enumerate().take(SLOTS) {
            let screen = self.slots[n].take().and_then(|slot| slot.screen);
            self.slots[n] = fact.map(|fact| Slot { fact, screen });
        }
        self.ended.extend(news.ended);
        self.finished.extend(news.finished);
        self.messages.extend(news.messages);
    }

    /// The snapshots of the screens that changed.
    pub(in crate::core::agent::sessions::terms_io) fn screens(
        &mut self,
        snaps: Vec<(usize, Snap)>,
    ) {
        for (n, snap) in snaps {
            if let Some(slot) = self.slots.get_mut(n).and_then(Option::as_mut) {
                slot.screen = Some(snap);
            }
        }
    }

    /// Take the sessions that ended since the last call: their numbers.
    pub(in crate::core::agent::sessions::terms_io) fn tick(&mut self) -> Vec<usize> {
        self.close_ended();
        mem::take(&mut self.ended)
    }

    /// The prompts and answers of each Claude Code session since the last call (CLIMSG-1).
    pub(in crate::core::agent::sessions::terms_io) fn messages(&mut self) -> Vec<(usize, Message)> {
        mem::take(&mut self.messages)
    }

    /// The sessions whose turn or command ended since the last call (ATTN-1).
    pub(in crate::core::agent::sessions::terms_io) fn finished(&mut self) -> Vec<usize> {
        mem::take(&mut self.finished)
    }
}
