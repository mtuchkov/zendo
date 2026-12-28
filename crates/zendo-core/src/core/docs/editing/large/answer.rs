//! The answers of the runtime to an owner of a large document: only the answer of the latest
//! request of its part counts (TICKET-1); a good one clears the failure and asks for the next read
//! of the view (A6W-24, A6W-26).
use std::ops::Range;

use super::owner::{Scanned, slot};
use super::{Failure, News, Out, Part, RETRIES, Scan};
use crate::core::shared::Ticket;
use crate::text::windows::{Kind, Read, Refused, Windows};
use std::mem;

impl super::Large {
    /// An answer of the runtime for this document; an answer for another one is dropped.
    pub(super) fn update(&mut self, msg: News) -> Vec<Out> {
        if msg.doc() != self.doc {
            return Vec::new();
        }
        match msg {
            News::Indexed {
                ticket,
                answer,
                grown,
                more,
                ..
            } => {
                let mut cmds = self.indexed(ticket, answer, (grown, more));
                cmds.extend(self.save_due());
                cmds
            }
            News::Read {
                part,
                ticket,
                read,
                answer,
                grown,
                ..
            } => self.read((part, ticket), &read, answer, grown),
            // The registry gives the answer of a save with the view (`saved`).
            News::Saved { .. } => Vec::new(),
        }
    }

    /// `grown`: the scan extended the one before; `more`: the file grew while the scan ran, and
    /// a first scan goes on at once from where it ended (A6W-31).
    fn indexed(
        &mut self,
        ticket: Ticket,
        answer: Result<Box<Scan>, Failure>,
        (grown, more): (bool, bool),
    ) -> Vec<Out> {
        // The windows of the scan before, which an append keeps; a late answer leaves them.
        let old = self.scanned.edit().take();
        if !self.scanned.resolve(ticket, None) {
            *self.scanned.edit() = old;
            return Vec::new();
        }
        let again = mem::take(&mut self.again);
        let scan = match answer {
            Ok(scan) => {
                // The edits of write mode start over the scan, or keep their base (A6W-102).
                if let Some(writing) = self.writing.as_mut() {
                    writing.scanned(&scan);
                }
                *scan
            }
            Err(failure) => {
                if failure == Failure::Changed {
                    *self.scanned.edit() = old;
                }
                let mut cmds = self.fail(failure);
                if again && !self.scanned.is_waiting() {
                    cmds.extend(self.touched());
                }
                // No scan runs any more: the failure has its own words (A6W-180, DOC-36).
                if !self.scanned.is_waiting() {
                    self.writing
                        .iter_mut()
                        .for_each(super::Writing::scan_failed);
                }
                return cmds;
            }
        };
        // The spot goes round the length that the file had at the start of the round, also while
        // the file grows: once it passed that length, the next scan checks from 0 again, and a new
        // round starts at the length of this scan (A6W-41, A6W-50, A6W-60). A whole scan checked
        // each block: a new round starts after it, also when the file shrank (A6W-70).
        (self.spot, self.round) = match old.as_ref().filter(|_| grown) {
            Some(old) => {
                let round = if self.round == 0 {
                    old.stamp.len
                } else {
                    self.round
                };
                let end = self.spot(old.stamp.len).end;
                if end < round {
                    (end, round)
                } else {
                    (0, scan.stamp.len)
                }
            }
            None => (0, 0),
        };
        let kept = old.map(|old| old.windows).filter(|_| grown);
        let windows =
            kept.and_then(|mut windows| windows.grow(scan.index.clone()).then_some(windows));
        let windows = windows.unwrap_or_else(|| Windows::new(scan.index, self.shape));
        let first = windows.first_reads();
        *self.scanned.edit() = Some(Scanned {
            windows,
            sums: scan.sums,
            stamp: scan.stamp,
        });
        (self.failed, self.doubt, self.ended) = (None, None, self.scans);
        if again {
            return self.touched();
        }
        if more && !grown {
            return self.scan();
        }
        let mut cmds: Vec<Out> = first
            .into_iter()
            .flat_map(|read| self.ask(read.kind.into(), read))
            .collect();
        cmds.extend(self.want());
        cmds
    }

    /// The answer of a read; a file that grew since the scan is scanned for its new part, once
    /// for each view (A6W-31).
    fn read(
        &mut self,
        (part, ticket): (Part, Ticket),
        read: &Read,
        answer: Result<Vec<u8>, Failure>,
        grown: bool,
    ) -> Vec<Out> {
        if !self.reads[slot(part)].resolve(ticket, ()) {
            return Vec::new();
        }
        self.asked[slot(part)] = None;
        let answer = answer.and_then(|text| self.take(part, read, text));
        if answer == Err(Failure::Changed) {
            (self.changed, self.doubt) = (Some(part), Some(read.bytes.clone()));
        }
        let Err(failure) = answer else {
            return self.good(part, grown);
        };
        self.fail(failure)
    }

    /// A good read of `part`: it clears the failure, and ends the row of changes when the last
    /// change was not seen by a read of another part (A6W-40).
    fn good(&mut self, part: Part, grown: bool) -> Vec<Out> {
        self.failed = None;
        if self.changed.is_none_or(|changed| changed == part) {
            (self.changes, self.changed) = (0, None);
        }
        if grown && !self.extended {
            self.extended = true;
            return self.scan();
        }
        self.want()
    }

    /// Keeps the text of `read` in the windows, unless it would push the window of the view out
    /// of the ring: a read of an old view, or a read ahead (A6W-3, A6W-21). The read of the place
    /// for the view that shows is always kept: `want` planned it for the ring, and a read that it
    /// dropped would be asked again without an end (A6W-90).
    fn take(&mut self, part: Part, read: &Read, text: Vec<u8>) -> Result<(), Failure> {
        let view = self.view.as_ref().and_then(|view| self.reach(view));
        let own = part == Part::Place && self.placed.is_some() && self.placed == self.view;
        let Some(scanned) = self.scanned.edit().as_mut() else {
            return Ok(());
        };
        let covers = view
            .as_ref()
            .is_none_or(|view| read.bytes.start <= view.start && view.end <= read.bytes.end);
        let keep = read.kind != Kind::Place
            || ((own || covers) && part == Part::Place)
            || keeps(&scanned.windows, read, view.as_ref());
        if !keep {
            return Ok(());
        }
        match scanned.windows.take(read, text) {
            Ok(()) => Ok(()),
            Err(Refused::Length { .. }) => Err(Failure::Changed),
            Err(refused) => Err(Failure::Failed(format!(
                "the read of the bytes {:?} does not fit the windows: {refused:?}",
                read.bytes
            ))),
        }
    }

    /// The failure of a scan or a read: a change scans again, until `RETRIES` changes in a row;
    /// any other failure is kept for the view.
    pub(super) fn fail(&mut self, failure: Failure) -> Vec<Out> {
        if failure == Failure::Changed {
            self.changes += 1;
            if self.changes < RETRIES {
                return self.scan();
            }
            // The windows of a file that changes show nothing; they stay for the next scan.
            let mut cmds = self.cancel_reads();
            self.stopped = true;
            cmds.extend(super::cancel(self.doc, Part::Index, self.scanned.cancel()));
            self.failed = Some(failure.words());
            return cmds;
        }
        self.failed = Some(failure.words());
        // The scan of a touch that waited for the reads does not wait for a read that failed.
        if self.pending && self.idle() {
            return self.scan();
        }
        Vec::new()
    }
}

/// Whether `read` goes into the ring with no window that holds bytes of `view` pushed out: the
/// ring pushes out its oldest windows until the read has room.
fn keeps(windows: &Windows, read: &Read, view: Option<&Range<u64>>) -> bool {
    let Some(view) = view else { return true };
    let need = (read.bytes.end - read.bytes.start).saturating_sub(windows.room());
    let places: Vec<Range<u64>> = windows
        .held()
        .into_iter()
        .filter(|held| held.kind == Kind::Place)
        .map(|held| held.bytes)
        .collect();
    let mut freed = 0;
    places
        .iter()
        .rev()
        .take_while(|bytes| {
            let more = freed < need;
            freed += bytes.end - bytes.start;
            more
        })
        .all(|bytes| bytes.end <= view.start || view.end <= bytes.start)
}

#[cfg(test)]
#[path = "answer_tests.rs"]
mod tests;
