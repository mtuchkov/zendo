//! The save of the draft of a large document and the scans after it (DOC-31, A6W-102, A6W-132):
//! the draft that a save sends, the answer of the save, and the draft over the scan of the file
//! that the save wrote, with the ops made since.
use super::{Draft, SNAPSHOT_CHARS, Saving, Scan, Told, Writing};
use crate::core::shared::Ticket;
use std::mem;

impl Writing {
    /// The draft to save, with the ticket of its save: none while a save runs (it goes again after
    /// it), with no edit, or in a conflict.
    pub(in crate::core::docs::editing::large) fn start_save(
        &mut self,
    ) -> Option<(Ticket, Box<Draft>)> {
        if self.saving != Saving::Idle {
            self.again |= self.changes != self.asked;
            return None;
        }
        self.asked = self.changes;
        if self.conflict || !self.draft.edits().edited() {
            return None;
        }
        (self.saving, self.sent_lines, self.again, self.refused) =
            (Saving::Sent, self.draft.edits().lines(), false, None);
        Some((self.save.start().0, Box::new(self.draft.clone())))
    }

    /// The answer of the save with `ticket`, as `told`. True when it
    /// wrote: the draft waits for the scan of the file, with the lines of the view `snapshot` from
    /// the line `top`. Else the edits stay in the draft, not saved, and the autosave waits for the
    /// next change; after a change of the file they are a conflict (A6W-102).
    pub(in crate::core::docs::editing::large) fn saved(
        &mut self,
        ticket: Ticket,
        told: Told,
        (top, snapshot): (usize, Vec<String>),
    ) -> bool {
        if !self.save.resolve(ticket, ()) {
            return false;
        }
        // The words of a late save named a save that runs. Where it ends, so does their warning:
        // what follows, a failure, a backup, or the save of keys typed since, has its own words,
        // and the next quit tries it again or stays for it (A6W-202, WRITE-34, DOC-36).
        self.warned &= !mem::take(&mut self.late);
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
                    ..Self::new(scan)
                }
            }
            Saving::Idle => (self.over, self.conflict) = (false, true),
        }
        self.due =
            self.saving == Saving::Idle && mem::take(&mut self.again) && self.changed_since_save();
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
        // The words of keys that waited for this scan end with it, as at the answer of a save.
        self.warned &= !mem::take(&mut self.late);
        self.saving = Saving::Idle;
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
    }

    /// A save runs and has not answered.
    pub fn sent(&self) -> bool {
        self.saving == Saving::Sent
    }

    /// The time limit of the exit ended while the save ran, or while the edits made since waited
    /// for the scan after it: they are in no file, and the user is told (DOC-36).
    pub(in crate::core::docs::editing::large) fn outlast(&mut self) {
        (self.late, self.warned) = (true, true);
    }

    /// The time limit of the exit ended while the save ran, or while the edits made since waited
    /// for the scan after it, and that has not ended since: the edits are in no file (DOC-36).
    pub fn late(&self) -> bool {
        self.late
    }

    /// The scan of the file failed, and no scan runs any more: the words of keys that waited for
    /// it at the time limit of the exit end, as at the end of a scan (A6W-180, DOC-36).
    pub(in crate::core::docs::editing::large) fn scan_failed(&mut self) {
        if self.saving == Saving::Written {
            self.warned &= !mem::take(&mut self.late);
        }
    }

    /// The edits go: the draft starts over `scan`, with no undo.
    pub(in crate::core::docs::editing::large) fn drop_edits(&mut self, scan: &Scan) {
        *self = Self {
            on: self.on,
            col: self.col,
            ..Self::new(scan)
        };
    }
}
