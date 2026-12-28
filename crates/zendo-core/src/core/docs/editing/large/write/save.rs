//! The save of the draft of a large document and the scans after it (DOC-31, A6W-102, A6W-132):
//! the draft that a save sends, the answer of the save, and the draft over the scan of the file
//! that the save wrote, with the ops made since. A draft that leaves its base leaves the copy of
//! the base too (DOC-37).
use super::copy::Copy;
use super::{Draft, SNAPSHOT_CHARS, Saving, Scan, Told, Writing};
use crate::core::shared::Ticket;
use crate::text::windows::Edits;
use std::mem;

impl Writing {
    /// The draft to save, with the ticket of its save: none while a save runs (it goes again after
    /// it), with no edit, or in a conflict, but for the save after the scan that made it, and after
    /// its failure, which merge the edits or keep them in `name~~` (DOC-44, DOC-40, WRITE-18).
    pub(in crate::core::docs::editing::large) fn start_save(
        &mut self,
    ) -> Option<(Ticket, Box<Draft>)> {
        if self.saving != Saving::Idle {
            self.again |= self.changes != self.asked;
            return None;
        }
        self.asked = self.changes;
        let recover = mem::take(&mut self.recover);
        if (self.conflict && !recover) || !self.draft.edits().edited() {
            return None;
        }
        (self.saving, self.sent_lines, self.again, self.refused) =
            (Saving::Sent, self.draft.edits().lines(), false, None);
        Some((self.save.start().0, Box::new(self.draft.clone())))
    }

    /// The answer of the save with `ticket`, as `told`. True when it
    /// wrote: the draft waits for the scan of the file, with the lines of the view `snapshot` from
    /// the line `top`. Edits that the save kept in `name~~` go (DOC-31). Else the edits stay in
    /// the draft, not saved, and the autosave waits for the next change; after a change of the
    /// file they are a conflict (A6W-102).
    pub(in crate::core::docs::editing::large) fn saved(
        &mut self,
        ticket: Ticket,
        told: Told,
        (top, snapshot): (usize, Vec<String>),
    ) -> bool {
        if !self.save.resolve(ticket, ()) {
            return false;
        }
        if let Told::Written(written) | Told::Merged(written) = &told {
            self.copy.saved(Some(written.copied));
        } else {
            self.copy.saved(None);
        }
        if matches!(told, Told::Kept | Told::Merged(_)) {
            self.kept();
            return false;
        }
        // A failed save of a conflict goes again at the next save or quit (DOC-40, WRITE-7).
        self.recover |= told == Told::Failed && self.conflict;
        let (changed, refused) = (
            told == Told::Changed,
            match told {
                Told::Failed => Some(true),
                Told::Waits => Some(false),
                _ => None,
            },
        );
        if let Told::Written(written) = told {
            (self.saving, self.wrote) = (Saving::Written, Some(written));
            self.snapshot = Some((
                top,
                snapshot
                    .into_iter()
                    .map(|line| line.chars().take(SNAPSHOT_CHARS).collect())
                    .collect(),
            ));
            return true;
        }
        (self.saving, self.conflict, self.refused) =
            (Saving::Idle, self.conflict || changed, refused);
        self.since.clear();
        false
    }

    /// A scan of the file ended: the draft of a written save starts over it with the ops made since;
    /// a draft over its bytes stays; a draft with no edit starts over it; else the edits are a
    /// conflict. A save that was asked while one ran is `due` once the draft is over the file.
    pub(in crate::core::docs::editing::large) fn scanned(&mut self, scan: &Scan) {
        match self.saving {
            Saving::Written => self.rebase(scan),
            // The scan may see the write of the save before its answer: the answer decides.
            Saving::Sent => self.over = self.draft.is_over(scan),
            Saving::Idle if self.draft.is_over(scan) => (self.over, self.conflict) = (true, false),
            Saving::Idle if !self.draft.edits().edited() => {
                *self = Self {
                    on: self.on,
                    col: self.col,
                    copy: self.copy.left(),
                    ..Self::new(scan)
                }
            }
            // The scan that makes the edits a conflict sends their save once (DOC-31, WRITE-18).
            Saving::Idle => {
                (self.over, self.conflict, self.recover) = (false, true, !self.conflict)
            }
        }
        let again = mem::take(&mut self.again) && self.changed_since_save();
        self.due = self.saving == Saving::Idle && (again || self.recover);
    }

    /// The draft over the scan of the file that the save wrote, with the ops made since. A scan
    /// of other bytes than the save wrote, which another program changed after the write, makes
    /// the ops made since a conflict (A6W-132).
    fn rebase(&mut self, scan: &Scan) {
        let mut draft = Draft::new(scan);
        // The ops made during the save count the lines of the bytes that it wrote: only a scan of
        // those bytes is their base (A6W-132). With no such op, any scan is a base.
        let wrote = self.wrote.take().is_some_and(|wrote| wrote.is_of(scan));
        let fits = (wrote && draft.edits().lines() == self.sent_lines) || self.since.is_empty();
        let replayed = fits
            && self.since.iter().all(|op| {
                draft
                    .edits_mut()
                    .replace(op.at..op.at + op.removed.len(), op.added.clone())
            });
        self.saving = Saving::Idle;
        // The copy holds the bytes that the save wrote: only a draft over them keeps it (DOC-37).
        if !(wrote && replayed) {
            self.copy = self.copy.left();
        }
        if !replayed {
            (self.over, self.conflict) = (false, true);
            return;
        }
        (self.draft, self.over, self.conflict) = (draft, true, false);
        self.since.clear();
        self.asked = if self.draft.edits().edited() {
            self.asked
        } else {
            self.changes
        };
        // Write mode ended with all edits saved: the copy goes (DOC-37).
        if !self.on && !self.draft.edits().edited() {
            self.copy = self.copy.left();
        }
    }

    /// The save kept the edits that it sent in `name~~`, or merged them into the file (DOC-38,
    /// DOC-43): they go from the draft, with their undo, and the draft starts over the next scan.
    /// Edits made while the save ran are in no file: they stay, a conflict.
    fn kept(&mut self) {
        (self.saving, self.over) = (Saving::Idle, false);
        if !mem::take(&mut self.since).is_empty() {
            self.conflict = true;
            return;
        }
        let lines = self.draft.edits().file_lines();
        *self.draft.edits_mut() = Edits::new(lines);
        (self.undo, self.redo) = (Vec::new(), Vec::new());
        (self.conflict, self.warned, self.asked) = (false, false, self.changes);
    }

    /// The edits go: the draft starts over `scan`, with no undo.
    pub(in crate::core::docs::editing::large) fn drop_edits(&mut self, scan: &Scan) {
        *self = Self {
            on: self.on,
            col: self.col,
            copy: self.copy.left(),
            ..Self::new(scan)
        };
    }

    /// A save of the conflict may go: after the scan that made it, or after its failure (DOC-40).
    pub fn recovers(&self) -> bool {
        self.recover
    }

    /// The copy of the base (DOC-37).
    pub(in crate::core::docs::editing::large) fn copy(&mut self) -> &mut Copy {
        &mut self.copy
    }

    /// Write mode ends: with all edits saved, the copy goes (DOC-37).
    pub(in crate::core::docs::editing::large) fn leave(&mut self) {
        self.on = false;
        if !self.unsaved() {
            self.copy = self.copy.left();
        }
    }
}
