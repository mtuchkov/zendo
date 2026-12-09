//! Write mode of a large document (A6b stage 5b, DOC-32): the edits go into the `Draft` of the
//! document, a piece list over the lines of the file, never into a copy of its text (DOC-27). Each
//! change is an `Op` over the lines of the edited document: the lines that it took away and the
//! lines that it put in, as text. Undo and redo apply the ops back and again.
//!
//! The save sends a copy of the draft off the loop (DOC-31). The edits made while it runs are the
//! ops `since`: when the save wrote the file, the next scan of the file counts the lines of the
//! document that was saved, so the draft starts over that scan with those ops again, and the undo
//! goes on over them, as an op names lines of the document, not of the file. A scan of other bytes
//! while the edits are not saved makes them a conflict (A6W-102): they stay, not saved, until a
//! scan sees the bytes of their base again, or the user drops them.
use super::{Draft, Scan, Written};
use crate::core::shared::{Latest, Ticket};

/// One change of the lines of the edited document: the lines `at..at + removed.len()` became the
/// lines `added`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Op {
    pub at: usize,
    pub removed: Vec<String>,
    pub added: Vec<String>,
}

impl Op {
    /// The op that takes this one back.
    fn undone(&self) -> Op {
        Op { at: self.at, removed: self.added.clone(), added: self.removed.clone() }
    }

    /// This op and `next` as one, when both change the same one line: typing in a line is one step
    /// of the undo, and the ops of a save keep one copy of the line.
    fn merge(&mut self, next: &Op) -> bool {
        let one = |op: &Op| op.removed.len() == 1 && op.added.len() == 1;
        if self.at != next.at || !one(self) || !one(next) || self.added != next.removed {
            return false;
        }
        self.added.clone_from(&next.added);
        true
    }
}

/// What the save of the draft did, as the write mode takes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Told {
    /// The file holds these bytes.
    Written(Written),
    /// The file changed: nothing is written.
    Changed,
    /// Nothing is written for another reason: a backup that waits, a failure.
    Other,
}

/// Where the save of the draft is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Saving {
    #[default]
    Idle,
    /// The runtime saves the draft.
    Sent,
    /// The file holds the saved document: the draft waits for the scan of it.
    Written,
}

/// The write mode of one large document: its draft, the cursor column, the undo and the save.
#[derive(Debug)]
pub struct Writing {
    pub(super) draft: Draft,
    /// Write mode is on; the draft stays after it, while it is not saved.
    pub(super) on: bool,
    /// The char of the cursor in its line; the line is the row of the view.
    pub(super) col: usize,
    undo: Vec<Op>,
    redo: Vec<Op>,
    /// The ops since the save was sent, for the draft over the scan of the saved file.
    since: Vec<Op>,
    /// The lines of the document that the running save writes.
    sent_lines: usize,
    /// The bytes that the last save wrote, until the scan after it (A6W-132).
    wrote: Option<Written>,
    save: Latest<()>,
    saving: Saving,
    /// A save was asked while one ran: it goes when the draft is over the saved file.
    again: bool,
    /// The scan that ended let the save that was asked go now.
    pub(super) due: bool,
    /// The draft counts the lines of the windows that show: the view shows the edits.
    pub(super) over: bool,
    /// A scan of other bytes came while edits were not saved (A6W-102).
    conflict: bool,
    /// The lines of the view when the save wrote the file, from its line `.0`, until the windows
    /// of the new scan hold them: the view does not flicker to "loading".
    snapshot: Option<(usize, Vec<String>)>,
    /// The changes made, and the changes that the last save asked for.
    changes: u64,
    asked: u64,
    /// The user was told that a second esc or quit drops edits that cannot be saved.
    pub(super) warned: bool,
    /// The last save did not write, for a backup that waits or a failure, and no save ran since.
    pub(super) refused: bool,
}

/// The chars of a line of the snapshot: the view shows no more of a line.
const SNAPSHOT_CHARS: usize = 4096;

impl Writing {
    /// Write mode over the file of `scan`, with no edit.
    pub(super) fn new(scan: &Scan) -> Self {
        let draft = Draft::new(scan);
        Self { draft, on: true, col: 0, undo: Vec::new(), redo: Vec::new(), since: Vec::new(), sent_lines: 0, wrote: None, save: Latest::new(()), saving: Saving::Idle, again: false, due: false, over: true, conflict: false, snapshot: None, changes: 0, asked: 0, warned: false, refused: false }
    }

    pub fn draft(&self) -> &Draft {
        &self.draft
    }

    /// Write mode is on.
    pub fn on(&self) -> bool {
        self.on
    }

    pub fn col(&self) -> usize {
        self.col
    }

    /// The edits are not in the file.
    pub fn unsaved(&self) -> bool {
        self.draft.edits().edited() || self.saving != Saving::Idle
    }

    /// A save runs, or waits for the scan of the file that it wrote.
    pub fn saving(&self) -> bool {
        self.saving != Saving::Idle
    }

    /// The user was told that a second esc or quit drops the edits that cannot be saved.
    pub fn warned(&self) -> bool {
        self.warned
    }

    /// The draft waits for the scan of the file that its save wrote.
    pub fn waits_for_scan(&self) -> bool {
        self.saving == Saving::Written
    }

    /// The edits that go when the document closes now: all the edits that are not saved; while
    /// the draft waits for the scan after a save that wrote, only the ops made since.
    pub fn lost_on_close(&self) -> bool {
        match self.saving {
            Saving::Written => !self.since.is_empty(),
            _ => self.unsaved(),
        }
    }

    /// The edits are over another file than the one on the disk now (A6W-102).
    pub fn conflict(&self) -> bool {
        self.conflict
    }

    /// The autosave has a change to save: made since the last save asked, not in a conflict.
    pub fn changed_since_save(&self) -> bool {
        self.changes != self.asked && !self.conflict
    }

    /// Applies `op` to the draft: it goes into the undo, and into the ops of a save that runs.
    pub(super) fn apply(&mut self, op: Op) -> bool {
        if !self.replace(&op) {
            return false;
        }
        self.redo.clear();
        push(&mut self.undo, op);
        true
    }

    /// Takes back the last op; the line where it was.
    pub(super) fn undo(&mut self) -> Option<usize> {
        let op = self.undo.pop()?;
        let back = op.undone();
        self.replace(&back).then(|| self.redo.push(op));
        Some(back.at)
    }

    /// Does again the last op that undo took back; the line where it is.
    pub(super) fn redo(&mut self) -> Option<usize> {
        let op = self.redo.pop()?;
        self.replace(&op).then(|| self.undo.push(op.clone()));
        Some(op.at)
    }

    fn replace(&mut self, op: &Op) -> bool {
        if !self.draft.edits_mut().replace(op.at..op.at + op.removed.len(), op.added.clone()) {
            return false;
        }
        if self.saving != Saving::Idle {
            push(&mut self.since, op.clone());
        }
        // A new key is not named by a warning before it (WRITE-34, A6W-191).
        (self.snapshot, self.warned) = (None, false);
        self.changes += 1;
        true
    }

    /// The draft to save, with the ticket of its save: none while a save runs (it goes again after
    /// it), with no edit, or in a conflict.
    pub(super) fn start_save(&mut self) -> Option<(Ticket, Box<Draft>)> {
        if self.saving != Saving::Idle {
            self.again |= self.changes != self.asked;
            return None;
        }
        self.asked = self.changes;
        if self.conflict || !self.draft.edits().edited() {
            return None;
        }
        (self.saving, self.sent_lines, self.again, self.refused) = (Saving::Sent, self.draft.edits().lines(), false, false);
        Some((self.save.start().0, Box::new(self.draft.clone())))
    }

    /// The answer of the save with `ticket`, as `told`. True when it
    /// wrote: the draft waits for the scan of the file, with the lines of the view `snapshot` from
    /// the line `top`. Else the edits stay in the draft, not saved, and the autosave waits for the
    /// next change; after a change of the file they are a conflict (A6W-102).
    pub(super) fn saved(&mut self, ticket: Ticket, told: Told, (top, snapshot): (usize, Vec<String>)) -> bool {
        if !self.save.resolve(ticket, ()) {
            return false;
        }
        let changed = told == Told::Changed;
        if let Told::Written(written) = told {
            (self.saving, self.wrote) = (Saving::Written, Some(written));
            self.snapshot = Some((top, snapshot.into_iter().map(|line| line.chars().take(SNAPSHOT_CHARS).collect()).collect()));
            return true;
        }
        (self.saving, self.conflict, self.refused) = (Saving::Idle, self.conflict || changed, !changed);
        self.since.clear();
        false
    }

    /// A scan of the file ended: the draft of a written save starts over it with the ops made since;
    /// a draft over its bytes stays; a draft with no edit starts over it; else the edits are a
    /// conflict. A save that was asked while one ran is `due` once the draft is over the file.
    pub(super) fn scanned(&mut self, scan: &Scan) {
        match self.saving {
            Saving::Written => self.rebase(scan),
            // The scan may see the write of the save before its answer: the answer decides.
            Saving::Sent => self.over = self.draft.is_over(scan),
            Saving::Idle if self.draft.is_over(scan) => (self.over, self.conflict) = (true, false),
            Saving::Idle if !self.draft.edits().edited() => *self = Self { on: self.on, col: self.col, ..Self::new(scan) },
            Saving::Idle => (self.over, self.conflict) = (false, true),
        }
        self.due = self.saving == Saving::Idle && std::mem::take(&mut self.again) && self.changed_since_save();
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
        let replayed = fits && self.since.iter().all(|op| draft.edits_mut().replace(op.at..op.at + op.removed.len(), op.added.clone()));
        self.saving = Saving::Idle;
        if !replayed {
            (self.over, self.conflict) = (false, true);
            return;
        }
        (self.draft, self.over, self.conflict) = (draft, true, false);
        self.since.clear();
        self.asked = if self.draft.edits().edited() { self.asked } else { self.changes };
    }

    /// The edits go: the draft starts over `scan`, with no undo.
    pub(super) fn drop_edits(&mut self, scan: &Scan) {
        *self = Self { on: self.on, col: self.col, ..Self::new(scan) };
    }

    /// The text of the line `line` of the view from the snapshot of the last save.
    pub(super) fn snapshot(&self, line: usize) -> Option<&str> {
        let (top, lines) = self.snapshot.as_ref()?;
        lines.get(line.checked_sub(*top)?).map(String::as_str)
    }

    /// The memory that the write mode holds: the draft, the ops of the undo and of a save, and
    /// the snapshot (DOC-27: added text only).
    pub fn memory(&self) -> usize {
        let ops = |ops: &[Op]| ops.iter().flat_map(|op| op.removed.iter().chain(&op.added)).map(String::capacity).sum::<usize>();
        let snapshot = self.snapshot.as_ref().map_or(0, |(_, lines)| lines.iter().map(String::capacity).sum());
        self.draft.memory() + ops(&self.undo) + ops(&self.redo) + ops(&self.since) + snapshot
    }
}

/// `op` at the end of `ops`, as one op with the last when both change the same one line.
fn push(ops: &mut Vec<Op>, op: Op) {
    if !ops.last_mut().is_some_and(|last| last.merge(&op)) {
        ops.push(op);
    }
}

#[cfg(test)]
#[path = "write_tests.rs"]
mod tests;
