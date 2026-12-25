//! The requests of the owner of a large document to the runtime (A6b draft, the read off the
//! loop): the scan of the file, the reads of the windows and of the place of the view, each with
//! its ticket, and the cancels of the requests that are not needed any more (TICKET-7).
use std::ops::Range;

use super::owner::{READS, slot};
use super::{Check, Cmd, Large, Out, Part, Scan};
use crate::text::windows::Read;

impl Large {
    /// A new scan of the file, which knows the scan before; the reads that wait are cancelled.
    /// The scan checks the bytes of the windows, of the read that saw the last change (A6W-40), and
    /// the spot (A6W-41) before it extends the scan before.
    pub(super) fn scan(&mut self) -> Vec<Out> {
        let mut cmds = self.cancel_reads();
        (self.again, self.pending) = (false, false);
        let known = self.scanned.value().as_ref().map(|scanned| {
            Box::new(Scan {
                index: scanned.windows.index().clone(),
                sums: scanned.sums.clone(),
                stamp: scanned.stamp,
            })
        });
        let windows = self
            .scanned
            .value()
            .as_ref()
            .map(|scanned| {
                scanned
                    .windows
                    .held()
                    .into_iter()
                    .map(|held| held.bytes)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let spot = known.as_ref().map(|known| self.spot(known.stamp.len));
        let held = windows
            .into_iter()
            .chain(self.doubt.clone())
            .chain(spot)
            .collect();
        let (ticket, old) = self.scanned.start();
        self.scans += 1;
        cmds.extend(super::cancel(self.doc, Part::Index, old));
        cmds.push(Out::Do(Cmd::Index {
            doc: self.doc,
            ticket,
            path: self.path.clone(),
            known,
            held,
        }));
        cmds
    }

    /// The bytes besides the windows that the next scan of a file of `len` bytes checks: the
    /// budget of the windows from `spot`, from the start again once `spot` reaches the end.
    pub(super) fn spot(&self, len: u64) -> Range<u64> {
        let start = if self.spot < len { self.spot } else { 0 };
        start..start.saturating_add(self.shape.budget).min(len)
    }

    pub(super) fn cancel_reads(&mut self) -> Vec<Out> {
        self.asked = [None, None, None, None];
        let doc = self.doc;
        READS
            .into_iter()
            .filter_map(|part| super::cancel(doc, part, self.reads[slot(part)].cancel()))
            .collect()
    }

    /// The command of `read` for `part`, with the stamp and the sums of its blocks.
    pub(super) fn ask(&mut self, part: Part, read: Read) -> Vec<Out> {
        let Some(scanned) = self.ready() else {
            return Vec::new();
        };
        let block = scanned.windows.index().block();
        let (first, last) = (read.bytes.start / block, read.bytes.end.div_ceil(block));
        let sums = scanned
            .sums
            .iter()
            .skip(first as usize)
            .take((last - first) as usize)
            .copied()
            .collect();
        let check = Box::new(Check {
            stamp: scanned.stamp,
            block,
            first,
            sums,
        });
        let (ticket, old) = self.reads[slot(part)].start();
        self.asked[slot(part)] = Some(read.clone());
        let cancel = super::cancel(self.doc, part, old);
        cancel
            .into_iter()
            .chain([Out::Do(Cmd::Read {
                doc: self.doc,
                part,
                ticket,
                path: self.path.clone(),
                read,
                check,
            })])
            .collect()
    }

    /// The read of the place for the view; once no read waits, the scan of a touch that waited
    /// for the reads (A6W-51).
    pub(super) fn want(&mut self) -> Vec<Out> {
        let cmds = self.place();
        if self.pending && cmds.is_empty() && self.idle() {
            return self.scan();
        }
        cmds
    }

    /// The read of the place for the view, unless a read of the place waits, or a read of the head
    /// or the tail that waits holds the whole view.
    fn place(&mut self) -> Vec<Out> {
        let (Some(view), false) = (
            self.view.clone(),
            self.reads[slot(Part::Place)].is_waiting(),
        ) else {
            return Vec::new();
        };
        let Some(scanned) = self.ready() else {
            return Vec::new();
        };
        let Some(read) = scanned.windows.want(view.clone()) else {
            return Vec::new();
        };
        let reach = self.reach(&view);
        let pinned = self.asked[..2].iter().flatten().any(|asked| {
            reach.as_ref().is_some_and(|reach| {
                asked.bytes.start <= reach.start && reach.end <= asked.bytes.end
            })
        });
        if pinned {
            return Vec::new();
        }
        self.placed = Some(view);
        self.ask(Part::Place, read)
    }

    /// The bytes of the blocks that hold the lines of `view` in the document.
    pub(super) fn reach(&self, view: &Range<usize>) -> Option<Range<u64>> {
        let index = self.ready()?.windows.index();
        index.reach(view.start.min(index.lines())..view.end.min(index.lines()))
    }
}
