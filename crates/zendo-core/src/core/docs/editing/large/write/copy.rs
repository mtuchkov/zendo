//! The copy of the base of the draft of a large document (DOC-37, DOC-39, DOC-40, ADR 0053): the
//! base of a small document is in memory; the base of a large one is a copy on the disk, which the
//! core asks for and names, and the runtime makes. The first edit over a base asks for its copy,
//! and no key waits for it. A save that writes renews it with the bytes that it wrote. A copy of a
//! base that the draft left goes. A copy that failed, or met other bytes, is asked again by the
//! next save, unless it is the save of a conflict, whose file is off the base.
use crate::core::shared::large_draft;
use crate::core::shared::{Latest, Ticket};
use std::mem;

/// The copy of the base of a draft, and the copies to remove.
#[derive(Debug, Default)]
pub struct Copy {
    /// The ask of a copy that runs, and the key that it names.
    asked: Latest<()>,
    asking: Option<u64>,
    /// The copy that holds the base of the draft.
    held: Option<u64>,
    /// The copy of a save that runs, as the save named it.
    sent: Option<large_draft::Copy>,
    /// The last ask failed, or met another file: no copy is asked until the next save or base.
    refused: bool,
    /// The key of the last ask: the keys of a document go by turns, so that an ask never names a
    /// copy that a removal before it removes.
    turn: bool,
    /// The copies that are not needed any more.
    gone: Vec<u64>,
}

impl Copy {
    /// The ask of a copy of the base of a draft over the document `doc`, with its key: none while a
    /// copy is held or asked, or after a refusal.
    pub(in crate::core::docs::editing::large) fn ask(&mut self, doc: u64) -> Option<(Ticket, u64)> {
        if self.held.is_some() || self.asked.is_waiting() || self.refused {
            return None;
        }
        self.turn = !self.turn;
        let key = doc.saturating_mul(2) + u64::from(self.turn);
        self.asking = Some(key);
        Some((self.asked.start().0, key))
    }

    /// The answer of the ask `ticket`: the copy holds the base, or not; false for an old answer.
    pub(in crate::core::docs::editing::large) fn answered(
        &mut self,
        ticket: Ticket,
        holds: bool,
    ) -> bool {
        if !self.asked.resolve(ticket, ()) {
            return false;
        }
        let key = self.asking.take();
        if holds {
            self.held = key;
        } else {
            self.gone.extend(key);
            self.refused = true;
        }
        true
    }

    /// The ask of a copy by a save, after a copy that failed or met other bytes: none while a copy
    /// is held or asked (DOC-40).
    pub(in crate::core::docs::editing::large) fn retry(
        &mut self,
        doc: u64,
    ) -> Option<(Ticket, u64)> {
        if !mem::take(&mut self.refused) {
            return None;
        }
        self.ask(doc)
    }

    /// The copy of a save: the copy that holds the base, or the copy that is asked, which runs
    /// before the save in the ordered lane and is read only while it holds the base; and the key of
    /// its renewal.
    pub(in crate::core::docs::editing::large) fn for_save(&mut self) -> Option<large_draft::Copy> {
        self.refused = false;
        self.sent = self.held.or(self.asking).map(|held| large_draft::Copy {
            held,
            next: held ^ 1,
        });
        self.sent
    }

    /// The answer of the save: a save that wrote and renewed the copy holds it in the next key,
    /// and the copy before it goes; one that wrote without it leaves no copy of the new base. When
    /// the base does not `move`, as for keys typed during a merge, the copy before it stays, and
    /// the copy of the save goes.
    pub(in crate::core::docs::editing::large) fn saved(
        &mut self,
        wrote: Option<bool>,
        moves: bool,
    ) {
        let (Some(sent), Some(copied)) = (self.sent.take(), wrote) else {
            return;
        };
        // A save over a copy that was still asked decides that copy: a late answer is old.
        if self.asking == Some(sent.held) {
            (self.asking, self.refused) = (None, false);
            self.asked.cancel();
        }
        let (held, gone) = match (copied, moves) {
            (false, true) => (None, vec![sent.held, sent.next]),
            (false, false) => (Some(sent.held), vec![sent.next]),
            (true, true) => (Some(sent.next), vec![sent.held]),
            (true, false) => (Some(sent.held), vec![sent.next]),
        };
        self.held = held;
        self.gone.extend(gone);
    }

    /// The draft leaves its base: its copies go, and the next edit asks for a copy of the new one.
    pub(in crate::core::docs::editing::large) fn left(&mut self) -> Self {
        self.asked.cancel();
        let gone = [self.held.take(), self.asking.take()];
        // The tickets go on from the ask before: its late answer is old (TICKET-1).
        Self {
            turn: self.turn,
            asked: mem::take(&mut self.asked),
            gone: mem::take(&mut self.gone)
                .into_iter()
                .chain(gone.into_iter().flatten())
                .collect(),
            ..Self::default()
        }
    }

    /// The copies to remove, once.
    pub(in crate::core::docs::editing::large) fn take_gone(&mut self) -> Vec<u64> {
        mem::take(&mut self.gone)
    }

    /// A copy holds the base.
    #[cfg(test)]
    pub(super) fn held(&self) -> bool {
        self.held.is_some()
    }
}

#[cfg(test)]
#[path = "copy_tests.rs"]
mod tests;
