//! The owner of the windows of one large document: what it asks the runtime for, and what the view
//! gets from it.
use std::ops::Range;
use std::path::PathBuf;

use super::{Check, Failure, LargeCmd, Part, RETRIES, Row, Scan, Stamp};
use crate::core::app::{Cmd, Task};
use crate::core::shared::Latest;
use crate::text::windows::{Line, Read, Shape, Windows};

/// The windows over the index of one scan, with the sums of its blocks and the stamp of the file.
#[derive(Debug)]
pub(super) struct Scanned {
    pub(super) windows: Windows,
    pub(super) sums: Vec<u64>,
    pub(super) stamp: Stamp,
}

/// The reads of an owner, in the order of their places in its arrays.
pub(super) const READS: [Part; 4] = [Part::Head, Part::Tail, Part::Place, Part::Ahead];

/// The place of the read of `part` in the arrays of the reads.
pub(super) fn slot(part: Part) -> usize {
    READS.iter().position(|read| *read == part).unwrap_or(0)
}

/// The owner of the windows of one large document.
#[derive(Debug)]
pub struct Large {
    pub(super) doc: u64,
    path: PathBuf,
    pub(super) shape: Shape,
    /// The windows of the latest scan; none before the first scan ends or after a failure. While
    /// a scan waits, the windows of the scan before stay for an append (A6W-20), and show nothing.
    pub(super) scanned: Latest<Option<Scanned>>,
    /// The reads of the head, the tail, the place and the place ahead: each takes its latest
    /// answer only, and each has one read in flight at most (A6W-21).
    pub(super) reads: [Latest<()>; 4],
    /// The read of each part that waits.
    pub(super) asked: [Option<Read>; 4],
    /// The lines that the view shows: the place to read when a read ends.
    pub(super) view: Option<Range<usize>>,
    /// The words of the last failure, until a good answer.
    pub(super) failed: Option<String>,
    /// The changes of the file in a row (A6W-20).
    pub(super) changes: u32,
}

impl Large {
    /// The owner of the document `doc` at `path`, and the command of its scan. Only the registry
    /// opens one: it never gives a number twice (A6W-25).
    pub(super) fn open(doc: u64, path: PathBuf, shape: Shape) -> (Self, Vec<Cmd>) {
        let reads = [(); 4].map(|()| Latest::new(()));
        let mut large = Self { doc, path, shape, scanned: Latest::new(None), reads, asked: [None, None, None, None], view: None, failed: None, changes: 0 };
        let cmds = large.scan();
        (large, cmds)
    }

    pub fn doc(&self) -> u64 {
        self.doc
    }

    /// The windows of the last scan, unless a scan waits.
    pub(super) fn ready(&self) -> Option<&Scanned> {
        self.scanned.value().as_ref().filter(|_| !self.scanned.is_waiting())
    }

    /// The lines of the document, once its scan ended.
    pub fn lines(&self) -> Option<usize> {
        self.ready().map(|scanned| scanned.windows.index().lines())
    }

    /// The words of the last failure, until a good answer of a scan or a read.
    pub fn failed(&self) -> Option<&str> {
        self.failed.as_deref()
    }

    /// The view shows `view`, a span of lines: the read of the lines that no window holds, when no
    /// read of the place waits; else the view waits for it (A6W-21). After a failure with no
    /// windows the file is scanned again (A6W-24).
    pub fn show(&mut self, view: Range<usize>) -> Vec<Cmd> {
        self.view = Some(view);
        if self.failed.is_some() && self.scanned.value().is_none() && !self.scanned.is_waiting() {
            self.changes = self.changes.min(RETRIES - 1);
            return self.scan();
        }
        self.want()
    }

    /// The read of the lines `lines` ahead of the view, when no read ahead waits: its text goes
    /// into the ring only when it pushes out no window of the view (A6W-26).
    pub fn ahead(&mut self, lines: Range<usize>) -> Vec<Cmd> {
        let waits = self.reads[slot(Part::Ahead)].is_waiting();
        let Some(read) = self.ready().filter(|_| !waits).and_then(|scanned| scanned.windows.want(lines)) else { return Vec::new() };
        self.ask(Part::Ahead, read)
    }

    /// A line of the view for each line of `view` in the document; a line that no window holds is
    /// loading, or failed after a failure, and a line past the end has no row.
    pub fn rows(&self, view: Range<usize>) -> Vec<Row<'_>> {
        let missing = if self.failed.is_some() { Row::Failed } else { Row::Loading };
        let Some(scanned) = self.ready() else { return view.map(|_| missing.clone()).collect() };
        let row = |line| match line {
            Line::Held(text) => Some(Row::Text(text)),
            Line::Cut(text) => Some(Row::Cut(text)),
            Line::NotRead => Some(missing.clone()),
            Line::Past => None,
        };
        scanned.windows.lines(view).map_while(row).collect()
    }

    /// The bytes of `line` as the index guesses them, for the height of a line not read yet
    /// (A6W-26): the bytes of the block where the line starts over the lines that start in it.
    pub fn estimated_bytes(&self, line: usize) -> Option<u64> {
        let index = self.ready()?.windows.index();
        let block = index.newline_block(line).unwrap_or(0);
        let first = index.line_at_block(block)?;
        let next = index.line_at_block(block + 1).unwrap_or(index.lines());
        let bytes = index.bytes().min((block + 1) * index.block()) - block * index.block();
        Some(bytes / (next.saturating_sub(first).max(1) as u64))
    }

    /// The document closes: the tasks of its requests that wait are cancelled (TICKET-7).
    pub fn close(&mut self) -> Vec<Cmd> {
        let mut cmds = self.cancel_reads();
        cmds.extend(Cmd::cancel(Task::Large(self.doc, Part::Index), self.scanned.cancel()));
        cmds
    }

    /// A new scan of the file, which knows the scan before; the reads that wait are cancelled.
    pub(super) fn scan(&mut self) -> Vec<Cmd> {
        let mut cmds = self.cancel_reads();
        let known = self.scanned.value().as_ref().map(|scanned| Box::new(Scan { index: scanned.windows.index().clone(), sums: scanned.sums.clone(), stamp: scanned.stamp }));
        let (ticket, old) = self.scanned.start();
        cmds.extend(Cmd::cancel(Task::Large(self.doc, Part::Index), old));
        cmds.push(Cmd::Large(LargeCmd::Index { doc: self.doc, ticket, path: self.path.clone(), known }));
        cmds
    }

    fn cancel_reads(&mut self) -> Vec<Cmd> {
        self.asked = [None, None, None, None];
        let doc = self.doc;
        READS.into_iter().filter_map(|part| Cmd::cancel(Task::Large(doc, part), self.reads[slot(part)].cancel())).collect()
    }

    /// The command of `read` for `part`, with the stamp and the sums of its blocks.
    pub(super) fn ask(&mut self, part: Part, read: Read) -> Vec<Cmd> {
        let Some(scanned) = self.ready() else { return Vec::new() };
        let block = scanned.windows.index().block();
        let (first, last) = (read.bytes.start / block, read.bytes.end.div_ceil(block));
        let sums = scanned.sums.iter().skip(first as usize).take((last - first) as usize).copied().collect();
        let check = Box::new(Check { stamp: scanned.stamp, block, first, sums });
        let (ticket, old) = self.reads[slot(part)].start();
        self.asked[slot(part)] = Some(read.clone());
        let cancel = Cmd::cancel(Task::Large(self.doc, part), old);
        cancel.into_iter().chain([Cmd::Large(LargeCmd::Read { doc: self.doc, part, ticket, path: self.path.clone(), read, check })]).collect()
    }

    /// The read of the place for the view, unless a read of the place waits, or a read of the head
    /// or the tail that waits holds the whole view.
    pub(super) fn want(&mut self) -> Vec<Cmd> {
        let (Some(view), false) = (self.view.clone(), self.reads[slot(Part::Place)].is_waiting()) else { return Vec::new() };
        let Some(scanned) = self.ready() else { return Vec::new() };
        let Some(read) = scanned.windows.want(view.clone()) else { return Vec::new() };
        let reach = self.reach(&view);
        let pinned = self.asked[..2].iter().flatten().any(|asked| reach.as_ref().is_some_and(|reach| asked.bytes.start <= reach.start && reach.end <= asked.bytes.end));
        if pinned {
            return Vec::new();
        }
        self.ask(Part::Place, read)
    }

    /// The bytes of the blocks that hold the lines of `view` in the document.
    pub(super) fn reach(&self, view: &Range<usize>) -> Option<Range<u64>> {
        let index = self.ready()?.windows.index();
        index.reach(view.start.min(index.lines())..view.end.min(index.lines()))
    }

    /// The failure of a scan or a read: a change scans again, until `RETRIES` changes in a row;
    /// any other failure is kept for the view.
    pub(super) fn fail(&mut self, failure: Failure) -> Vec<Cmd> {
        if failure == Failure::Changed {
            self.changes += 1;
            if self.changes < RETRIES {
                return self.scan();
            }
            // The windows of a file that changes are not its text any more.
            let mut cmds = self.cancel_reads();
            *self.scanned.edit() = None;
            cmds.extend(Cmd::cancel(Task::Large(self.doc, Part::Index), self.scanned.cancel()));
            self.failed = Some(failure.words());
            return cmds;
        }
        self.failed = Some(failure.words());
        Vec::new()
    }
}
