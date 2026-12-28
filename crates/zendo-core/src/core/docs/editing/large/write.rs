//! Write mode of a large document (A6b stage 5b, DOC-32): the edits go into the `Draft` of the
//! document, a piece list over the lines of the file, never into a copy of its text (DOC-27). Each
//! change is an `Op` over the lines of the edited document: the lines that it took away and the
//! lines that it put in, as text. Undo and redo apply the ops back and again.
//!
//! The save sends a copy of the draft off the loop (DOC-31). The edits made while it runs are the
//! ops `since`: when the save wrote the file, the next scan of the file counts the lines of the
//! document that was saved, so the draft starts over that scan with those ops again, and the undo
//! goes on over them, as an op names lines of the document, not of the file. A scan of other bytes
//! while the edits are not saved makes them a conflict (A6W-102), and their save goes once: where
//! the file only grew, the runtime keeps them in `name~~` (DOC-31). Else they stay, not saved, until
//! a scan sees the bytes of their base again, or the user drops them.
use super::owner_save::Told;
use super::{Draft, Scan, Written};
use crate::core::shared::Latest;
use crate::text::windows::Edits;
use std::mem;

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
        Op {
            at: self.at,
            removed: self.added.clone(),
            added: self.removed.clone(),
        }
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
    draft: Draft,
    /// Write mode is on; the draft stays after it, while it is not saved.
    on: bool,
    /// The char of the cursor in its line; the line is the row of the view.
    col: usize,
    undo: Vec<Op>,
    redo: Vec<Op>,
    /// The ops since the save was sent, for the draft over the scan of the saved file.
    since: Vec<Op>,
    /// The edits that the running save sent: the lines of the document that it writes, and the
    /// edits that a merge puts into the file (DOC-38).
    sent: Option<Edits>,
    /// The edits that a save kept in `name~~` while keys were typed: after the choice of that
    /// backup, the save of the keys goes over the text that they make (WRITE-19).
    kept_sent: Option<Edits>,
    /// The bytes that the last save wrote, until the scan after it (A6W-132).
    wrote: Option<Written>,
    save: Latest<()>,
    saving: Saving,
    /// A save was asked while one ran: it goes when the draft is over the saved file.
    again: bool,
    /// The scan that ended let the save that was asked go now.
    due: bool,
    /// The draft counts the lines of the windows that show: the view shows the edits.
    over: bool,
    /// A scan of other bytes came while edits were not saved (A6W-102).
    conflict: bool,
    /// That scan made the conflict, or its save failed: a save goes (DOC-44, DOC-40).
    recover: bool,
    /// The copy of the base on the disk (DOC-37).
    copy: copy::Copy,
    /// The lines of the view from its line `.0` when the save wrote, until the new scan holds them.
    snapshot: Option<(usize, Vec<String>)>,
    /// The changes made, and the changes that the last save asked for.
    changes: u64,
    asked: u64,
    /// The user was told that a second esc or quit drops edits that cannot be saved.
    warned: bool,
    /// The last save did not write, and no save ran since: true for a failure (`refused()`).
    refused: Option<bool>,
}

/// The chars of a line of the snapshot.
const SNAPSHOT_CHARS: usize = 4096;

impl Writing {
    /// Write mode over the file of `scan`, with no edit.
    pub(super) fn new(scan: &Scan) -> Self {
        let draft = Draft::new(scan);
        Self {
            draft,
            on: true,
            col: 0,
            undo: Vec::new(),
            redo: Vec::new(),
            since: Vec::new(),
            sent: None,
            kept_sent: None,
            wrote: None,
            save: Latest::new(()),
            saving: Saving::Idle,
            again: false,
            due: false,
            over: true,
            conflict: false,
            recover: false,
            copy: copy::Copy::default(),
            snapshot: None,
            changes: 0,
            asked: 0,
            warned: false,
            refused: None,
        }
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

    /// Write mode starts again over the draft that stays.
    pub(super) fn turn_on(&mut self) {
        self.on = true;
    }

    /// The cursor goes to the char `col` of its line.
    pub(super) fn place(&mut self, col: usize) {
        self.col = col;
    }

    /// The draft counts the lines of the windows that show: the view shows the edits.
    pub fn over(&self) -> bool {
        self.over
    }

    /// The save that was asked while one ran goes now: true once, after the scan that let it go.
    pub(super) fn take_due(&mut self) -> bool {
        mem::take(&mut self.due)
    }

    /// The user is told that a second esc or quit drops the edits that cannot be saved.
    pub(super) fn warn(&mut self) {
        self.warned = true;
    }

    /// The last save did not write, and no save ran since: true for a failure, which one more try
    /// can write (WRITE-7), false for a backup that waits for the choice of the user.
    pub fn refused(&self) -> Option<bool> {
        self.refused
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
        if !self
            .draft
            .edits_mut()
            .replace(op.at..op.at + op.removed.len(), op.added.clone())
        {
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

    /// The text of the line `line` of the view from the snapshot of the last save.
    pub(super) fn snapshot(&self, line: usize) -> Option<&str> {
        let (top, lines) = self.snapshot.as_ref()?;
        lines.get(line.checked_sub(*top)?).map(String::as_str)
    }

    /// The memory that the write mode holds: the draft, the ops of the undo and of a save, and
    /// the snapshot (DOC-27: added text only).
    #[cfg(test)]
    pub fn memory(&self) -> usize {
        let ops = |ops: &[Op]| {
            ops.iter()
                .flat_map(|op| op.removed.iter().chain(&op.added))
                .map(String::capacity)
                .sum::<usize>()
        };
        let snapshot = self
            .snapshot
            .as_ref()
            .map_or(0, |(_, lines)| lines.iter().map(String::capacity).sum());
        self.draft.memory() + ops(&self.undo) + ops(&self.redo) + ops(&self.since) + snapshot
    }
}

/// `op` at the end of `ops`, as one op with the last when both change the same one line.
fn push(ops: &mut Vec<Op>, op: Op) {
    if !ops.last_mut().is_some_and(|last| last.merge(&op)) {
        ops.push(op);
    }
}

pub mod copy;
mod save;

#[cfg(test)]
#[path = "write_tests.rs"]
mod tests;
