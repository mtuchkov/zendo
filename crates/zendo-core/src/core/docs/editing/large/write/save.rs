//! The save of the draft of a large document and the scans after it (DOC-31, A6W-102, A6W-132):
//! the draft that a save sends, the answer of the save, and the draft over the scan of the file
//! that the save wrote, with the ops made since. A draft that leaves its base leaves the copy of
//! the base too (DOC-37).
use super::copy::Copy;
use super::{Draft, SNAPSHOT_CHARS, Saving, Scan, Told, Writing, Written};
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
        (self.saving, self.sent, self.again, self.refused) =
            (Saving::Sent, Some(self.draft.edits().clone()), false, None);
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
        // A merge with no key typed during it is a write: the view keeps its lines until the scan of
        // the merge, and the draft starts over it (DOC-38).
        let merge = matches!(told, Told::Merged(_)) && self.since.is_empty();
        let told = match told {
            Told::Merged(written) if self.since.is_empty() => Told::Written(written),
            told => told,
        };
        match &told {
            Told::Written(written) => self.copy.saved(Some(written.copied), true),
            Told::Merged(written) => self.copy.saved(Some(written.copied), false),
            _ => self.copy.saved(None, true),
        }
        if matches!(told, Told::Kept | Told::Merged(_)) {
            // The file holds the edits that the merge sent: the next merge is over them (DOC-38).
            if matches!(told, Told::Merged(_)) {
                self.draft.set_merged(self.sent.take());
            } else if !self.since.is_empty() {
                self.kept_sent = self.sent.take();
            }
            self.kept();
            return false;
        }
        // A save of a conflict that failed, or that met a backup that waits, goes again at the next
        // scan, save or quit (DOC-40, WRITE-7, WRITE-26).
        self.recover |= matches!(told, Told::Failed | Told::Waits) && self.conflict;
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
            // The old windows and the undo count other lines than the merged file: no key until
            // its scan, and no undo of the edits before it (DOC-32).
            self.over &= !merge;
            if merge {
                (self.undo, self.redo) = (Vec::new(), Vec::new());
            }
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
            // The file holds the base again: the edits that a merge put into it are not there (DOC-38).
            Saving::Idle if self.draft.is_over(scan) => {
                (self.over, self.conflict) = (true, false);
                self.draft.set_merged(None);
            }
            Saving::Idle if !self.draft.edits().edited() => {
                *self = Self {
                    on: self.on,
                    col: self.col,
                    copy: self.copy.left(),
                    ..Self::new(scan)
                }
            }
            // The scan that makes the edits a conflict sends their save; a later scan keeps a retry
            // that waits (DOC-44, DOC-40, WRITE-18).
            Saving::Idle => {
                self.recover |= !self.conflict;
                (self.over, self.conflict) = (false, true);
            }
        }
        let again = mem::take(&mut self.again) && self.changed_since_save();
        // A retry that met a backup that waits goes at the next save or quit, not at each scan:
        // it cannot write until the user chooses (WRITE-26).
        let retry = self.recover && self.refused != Some(false);
        self.due = self.saving == Saving::Idle && (again || retry);
    }

    /// The draft over the scan of the file that the save wrote, with the ops made since. A scan
    /// of other bytes than the save wrote, which another program changed after the write, makes
    /// the ops made since a conflict (A6W-132).
    fn rebase(&mut self, scan: &Scan) {
        let mut draft = Draft::new(scan);
        // The ops made during the save count the lines of the bytes that it wrote: only a scan of
        // those bytes is their base (A6W-132). With no such op, any scan is a base.
        let written = self.wrote.take();
        let wrote = written.as_ref().is_some_and(|wrote| wrote.is_of(scan));
        let sent_lines = self.sent.as_ref().map(Edits::lines);
        let fits = (wrote && Some(draft.edits().lines()) == sent_lines) || self.since.is_empty();
        let replayed = fits && self.replay(&mut draft);
        self.saving = Saving::Idle;
        // Another program changed the file after the write: the ops made since go again over the
        // copy of the bytes that the save wrote (DOC-44, WRITE-18).
        if !replayed && let Some(again) = written.and_then(|wrote| self.over_written(&wrote)) {
            (self.draft, self.over, self.conflict, self.recover) = (again, false, true, true);
            self.kept_sent = None;
            self.since.clear();
            return;
        }
        // The copy holds the bytes that the save wrote: only a draft over them keeps it (DOC-37).
        if !(wrote && replayed) {
            self.copy = self.copy.left();
        }
        if !replayed {
            (self.over, self.conflict) = (false, true);
            return;
        }
        (self.draft, self.over, self.conflict, self.kept_sent) = (draft, true, false, None);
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

    /// The ops made since the save was sent, over `draft`: false when one is not over its lines.
    fn replay(&self, draft: &mut Draft) -> bool {
        self.since.iter().all(|op| {
            draft
                .edits_mut()
                .replace(op.at..op.at + op.removed.len(), op.added.clone())
        })
    }

    /// A draft over the bytes `wrote` that the save wrote, with the ops made since: none when the
    /// copy of the base does not hold those bytes, or an op is not over their lines.
    fn over_written(&self, wrote: &Written) -> Option<Draft> {
        let lines = self.sent.as_ref()?.lines();
        let mut draft = Draft::over_written(wrote, lines);
        (wrote.copied && !self.since.is_empty() && self.replay(&mut draft)).then_some(draft)
    }

    /// The save kept the edits that it sent in `name~~` (DOC-38, DOC-43): they go from the draft,
    /// with their undo, and the draft starts over the next scan. Edits made while the save ran, or
    /// while a save merged, are in no file: the whole draft goes again, over the copy of its base
    /// (WRITE-18).
    fn kept(&mut self) {
        (self.saving, self.over) = (Saving::Idle, false);
        if !mem::take(&mut self.since).is_empty() {
            (self.conflict, self.recover) = (true, true);
            return;
        }
        let lines = self.draft.edits().file_lines();
        *self.draft.edits_mut() = Edits::new(lines);
        self.draft.set_merged(None);
        self.kept_sent = None;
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

    /// The backup that the last save met, or kept, is chosen: true when the save of the edits goes
    /// again. The file holds the chosen version, so a save that kept edits while keys were typed
    /// goes over the text of the kept edits: only the keys meet that version (WRITE-26, WRITE-19).
    pub(in crate::core::docs::editing::large) fn chosen(&mut self) -> bool {
        let waited = self.refused == Some(false) || (self.conflict && self.recover);
        if waited {
            self.refused = None;
            if let Some(kept) = self.kept_sent.take() {
                self.draft.set_merged(Some(kept));
            }
        }
        waited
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
