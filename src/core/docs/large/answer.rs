//! The answers of the runtime to an owner of a large document: only the answer of the latest
//! request of its part counts (TICKET-1); a good one clears the failure and asks for the next read
//! of the view (A6W-24, A6W-26).
use std::ops::Range;

use super::owner::{Scanned, slot};
use super::{Failure, LargeMsg, Part, Scan};
use crate::core::app::Cmd;
use crate::core::shared::Ticket;
use crate::text::windows::{Kind, Read, Refused, Windows};

impl super::Large {
    /// An answer of the runtime for this document; an answer for another one is dropped.
    pub fn update(&mut self, msg: LargeMsg) -> Vec<Cmd> {
        if msg.doc() != self.doc {
            return Vec::new();
        }
        match msg {
            LargeMsg::Indexed { ticket, answer, grown, more, .. } => self.indexed(ticket, answer, (grown, more)),
            LargeMsg::Read { part, ticket, read, answer, grown, .. } => self.read((part, ticket), &read, answer, grown),
        }
    }

    /// `grown`: the scan extended the one before; `more`: the file grew while the scan ran, and
    /// a first scan goes on at once from where it ended (A6W-31).
    fn indexed(&mut self, ticket: Ticket, answer: Result<Box<Scan>, Failure>, (grown, more): (bool, bool)) -> Vec<Cmd> {
        // The windows of the scan before, which an append keeps; a late answer leaves them.
        let old = self.scanned.edit().take();
        if !self.scanned.resolve(ticket, None) {
            *self.scanned.edit() = old;
            return Vec::new();
        }
        let scan = match answer {
            Ok(scan) => *scan,
            Err(Failure::Changed) => {
                *self.scanned.edit() = old;
                return self.fail(Failure::Changed);
            }
            Err(failure) => return self.fail(failure),
        };
        let kept = old.map(|old| old.windows).filter(|_| grown);
        let windows = kept.and_then(|mut windows| windows.grow(scan.index.clone()).then_some(windows));
        let windows = windows.unwrap_or_else(|| Windows::new(scan.index, self.shape));
        let first = windows.first_reads();
        *self.scanned.edit() = Some(Scanned { windows, sums: scan.sums, stamp: scan.stamp });
        self.failed = None;
        if more && !grown {
            return self.scan();
        }
        let mut cmds: Vec<Cmd> = first.into_iter().flat_map(|read| self.ask(read.kind.into(), read)).collect();
        cmds.extend(self.want());
        cmds
    }

    /// The answer of a read; a file that grew since the scan is scanned for its new part, once
    /// for each view (A6W-31).
    fn read(&mut self, (part, ticket): (Part, Ticket), read: &Read, answer: Result<Vec<u8>, Failure>, grown: bool) -> Vec<Cmd> {
        if !self.reads[slot(part)].resolve(ticket, ()) {
            return Vec::new();
        }
        self.asked[slot(part)] = None;
        match answer.and_then(|text| self.take(part, read, text)) {
            Ok(()) if grown && !self.extended => {
                (self.changes, self.failed, self.extended) = (0, None, true);
                self.scan()
            }
            Ok(()) => {
                (self.changes, self.failed) = (0, None);
                self.want()
            }
            Err(failure) => self.fail(failure),
        }
    }

    /// Keeps the text of `read` in the windows, unless it would push the window of the view out
    /// of the ring: a read of an old view, or a read ahead (A6W-3, A6W-21).
    fn take(&mut self, part: Part, read: &Read, text: Vec<u8>) -> Result<(), Failure> {
        let view = self.view.as_ref().and_then(|view| self.reach(view));
        let Some(scanned) = self.scanned.edit().as_mut() else { return Ok(()) };
        let covers = view.as_ref().is_none_or(|view| read.bytes.start <= view.start && view.end <= read.bytes.end);
        let keep = read.kind != Kind::Place || (covers && part == Part::Place) || keeps(&scanned.windows, read, view.as_ref());
        if !keep {
            return Ok(());
        }
        match scanned.windows.take(read, text) {
            Ok(()) => Ok(()),
            Err(Refused::Length { .. }) => Err(Failure::Changed),
            Err(refused) => Err(Failure::Failed(format!("the read of the bytes {:?} does not fit the windows: {refused:?}", read.bytes))),
        }
    }
}

/// Whether `read` goes into the ring with no window that holds bytes of `view` pushed out: the
/// ring pushes out its oldest windows until the read has room.
fn keeps(windows: &Windows, read: &Read, view: Option<&Range<u64>>) -> bool {
    let Some(view) = view else { return true };
    let need = (read.bytes.end - read.bytes.start).saturating_sub(windows.room());
    let places: Vec<Range<u64>> = windows.held().into_iter().filter(|held| held.kind == Kind::Place).map(|held| held.bytes).collect();
    let mut freed = 0;
    places.iter().rev().take_while(|bytes| {
        let more = freed < need;
        freed += bytes.end - bytes.start;
        more
    })
    .all(|bytes| bytes.end <= view.start || view.end <= bytes.start)
}
