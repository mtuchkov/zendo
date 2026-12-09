//! The owner of the windows of one large document: what it asks the runtime for, and what the view
//! gets from it.
use std::ops::Range;
use std::path::PathBuf;

use super::{Check, LargeCmd, Part, Row, Scan, Stamp};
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
    pub(super) path: PathBuf,
    pub(super) shape: Shape,
    /// The windows of the latest scan; none before the first scan ends or after a failure. While
    /// a scan waits, the windows of the scan before stay for an append (A6W-20), and show nothing.
    pub(super) scanned: Latest<Option<Scanned>>,
    /// The reads of the head, the tail, the place and the place ahead: each takes its latest
    /// answer only, and each has one read in flight at most (A6W-21).
    pub(super) reads: [Latest<()>; 4],
    /// The read of each part that waits, and the view that the read of the place is for.
    pub(super) asked: [Option<Read>; 4],
    pub(super) placed: Option<Range<usize>>,
    /// The lines that the view shows: the place to read when a read ends.
    pub(super) view: Option<Range<usize>>,
    /// The words of the last failure, until a good answer.
    pub(super) failed: Option<String>,
    /// The changes of the file in a row (A6W-20); an append is no change (A6W-31). Only a good
    /// read of the part whose read saw the last change ends the row (A6W-40).
    pub(super) changes: u32,
    /// The part whose read saw the last change, until a good read of it.
    pub(super) changed: Option<Part>,
    /// The bytes of the read that saw the last change: the next scans check them, until a scan
    /// ends well (A6W-40).
    pub(super) doubt: Option<Range<u64>>,
    /// The byte where the bytes that the next scan checks besides the windows start: each scan
    /// that extends the one before checks the budget of the windows from here, round the file
    /// (A6W-41).
    pub(super) spot: u64,
    /// The length at the start of the round of the spot; past it the spot starts from 0 (A6W-60).
    /// 0: no round yet, the next extending scan starts one; a whole good scan resets both (A6W-80).
    pub(super) round: u64,
    /// The watch told a change while a scan runs: one more scan follows it (A6W-43).
    pub(super) again: bool,
    /// The owner stopped after `RETRIES` changes: it shows nothing and keeps its windows for the
    /// scan that `touched` asks for.
    pub(super) stopped: bool,
    /// A scan for an append that a read told started since the last view: at most one for each
    /// view, so that a file that keeps growing is not scanned without an end.
    pub(super) extended: bool,
    /// The scan of a touch that came while the windows of a new scan held nothing: it waits until
    /// the reads of the head, the tail and the view end, so that a file that the watch tells of
    /// faster than a scan ends still shows its lines between two scans (A6W-51).
    pub(super) pending: bool,
    /// Write mode, and the edits that are not saved yet (DOC-32).
    pub(super) writing: Option<super::write::Writing>,
    /// The scans started, the number of the last scan that ended well, and the number of the scan
    /// that the place of the last open waits for: the first one that starts after the open
    /// (A6W-120).
    pub(super) scans: u64,
    pub(super) ended: u64,
    pub(super) wanted: u64,
}

impl Large {
    /// The owner of the document `doc` at `path`, and the command of its scan. Only the registry
    /// opens one: it never gives a number twice (A6W-25).
    pub(super) fn open(doc: u64, path: PathBuf, shape: Shape) -> (Self, Vec<Cmd>) {
        let reads = [(); 4].map(|()| Latest::new(()));
        let mut large = Self { doc, path, shape, scanned: Latest::new(None), reads, asked: [None, None, None, None], placed: None, view: None, failed: None, changes: 0, changed: None, doubt: None, spot: 0, round: 0, again: false, stopped: false, extended: false, pending: false, writing: None, scans: 0, ended: 0, wanted: 0 };
        let cmds = large.scan();
        (large, cmds)
    }

    pub fn doc(&self) -> u64 {
        self.doc
    }

    /// The windows of the last scan, unless a scan waits or the owner stopped.
    pub(super) fn ready(&self) -> Option<&Scanned> {
        self.scanned.value().as_ref().filter(|_| !self.scanned.is_waiting() && !self.stopped)
    }

    /// The windows that the view shows: of the last scan, also while a new scan runs, which may
    /// extend them or give new ones (A6W-51); none after a stop.
    pub(super) fn kept(&self) -> Option<&Scanned> {
        self.scanned.value().as_ref().filter(|_| !self.stopped)
    }

    /// The lines of the document, once its scan ended; while a new scan runs, the lines of the
    /// scan before; with the edits of write mode over the windows, the lines of the edited text.
    pub fn lines(&self) -> Option<usize> {
        let edited = self.writing.as_ref().filter(|writing| writing.over).map(|writing| writing.draft().edits().lines());
        self.kept().map(|scanned| edited.unwrap_or_else(|| scanned.windows.index().lines()))
    }

    /// A scan of the file runs.
    pub(super) fn scanning(&self) -> bool {
        self.scanned.is_waiting()
    }

    /// The words of the last failure, until a good answer of a scan or a read.
    pub fn failed(&self) -> Option<&str> {
        self.failed.as_deref()
    }

    /// The view shows `view`, a span of lines: the read of the lines that no window holds, when no
    /// read of the place waits; else the view waits for it (A6W-21). A view never scans the file:
    /// after a failure, `touched` does (A6W-31). A new view keeps the row of changes, and lets a
    /// good read of any part end it, as the read that saw the last change may not be asked again
    /// (A6W-40): a file that changes at each read stops also while the view moves (A6W-52).
    pub fn show(&mut self, view: Range<usize>) -> Vec<Cmd> {
        let view = self.file_view(view);
        if !self.stopped && self.view.as_ref() != Some(&view) {
            self.changed = None;
        }
        (self.view, self.extended) = (Some(view), false);
        self.want()
    }

    /// The watch tells that the file changed on disk: it is scanned again, from the windows that
    /// the owner keeps, also after a failure or a stop (A6W-24, A6W-31). A scan that runs is not
    /// cancelled: one more scan follows it (A6W-43). When the windows of the scan that ended hold
    /// nothing yet while a view shows, the reads of the head, the tail and the view go first, and
    /// the scan follows when they end: the document shows its lines between two scans, also when
    /// the watch tells of the file faster than a scan ends (A6W-51). The reads that wait are
    /// cancelled by the scan, as it may give another index, whose windows a read of the old sums
    /// must not fill.
    pub fn touched(&mut self) -> Vec<Cmd> {
        if self.scanned.is_waiting() {
            self.again = true;
            return Vec::new();
        }
        (self.stopped, self.extended) = (false, false);
        if !self.blank() {
            return self.scan();
        }
        self.pending = true;
        let first = self.ready().map(|scanned| scanned.windows.first_reads()).unwrap_or_default();
        let mut cmds: Vec<Cmd> = first.into_iter().flat_map(|read| self.ask(read.kind.into(), read)).collect();
        cmds.extend(self.want());
        cmds
    }

    /// A view shows, no read waits, and the windows of a scan that ended well hold nothing of a
    /// document that has lines (A6W-51).
    fn blank(&self) -> bool {
        let empty = |scanned: &Scanned| scanned.windows.held().is_empty() && !scanned.windows.first_reads().is_empty();
        self.view.is_some() && self.failed.is_none() && self.idle() && self.ready().is_some_and(empty)
    }

    /// No read of the owner waits.
    pub(super) fn idle(&self) -> bool {
        self.reads.iter().all(|read| !read.is_waiting())
    }

    /// The read of the lines `lines` ahead of the view, when no read ahead waits: its text goes
    /// into the ring only when it pushes out no window of the view (A6W-26).
    pub fn ahead(&mut self, lines: Range<usize>) -> Vec<Cmd> {
        let waits = self.reads[slot(Part::Ahead)].is_waiting();
        let Some(read) = self.ready().filter(|_| !waits).and_then(|scanned| scanned.windows.want(lines)) else { return Vec::new() };
        self.ask(Part::Ahead, read)
    }

    /// A line of the view for each line of `view` in the document; a line that no window holds is
    /// loading, or failed after a failure, and a line past the end has no row. With the edits of
    /// write mode over the windows, the lines of the edited text; a line that the windows of the
    /// scan after a save do not hold yet shows as before the save.
    pub fn rows(&self, view: Range<usize>) -> Vec<Row<'_>> {
        let missing = if self.failed.is_some() { Row::Failed } else { Row::Loading };
        let Some(scanned) = self.kept() else { return view.map(|_| missing.clone()).collect() };
        let row = |line| match line {
            Line::Held(text) => Some(Row::Text(text)),
            Line::Cut(text) => Some(Row::Cut(text)),
            Line::NotRead => Some(missing.clone()),
            Line::Past => None,
        };
        let Some(writing) = self.writing.as_ref().filter(|writing| writing.over) else { return scanned.windows.lines(view).map_while(row).collect() };
        let lines = writing.draft().edits().lines_of(&scanned.windows, view.clone()).zip(view);
        lines.map(|(line, n)| if let (Line::NotRead, Some(text)) = (&line, writing.snapshot(n)) { Line::Held(text.into()) } else { line }).map_while(row).collect()
    }

    /// The bytes of `line` as the index guesses them, for the height of a line not read yet
    /// (A6W-26): the bytes of the block where the line starts over the lines that start in it; for
    /// a line whose end is in a later block, the bytes from its block to the block of its end
    /// (A6W-35).
    pub fn estimated_bytes(&self, line: usize) -> Option<u64> {
        let index = self.ready()?.windows.index();
        let block = index.newline_block(line).unwrap_or(0);
        let end = index.newline_block(line + 1).map_or(index.bytes(), |end| end * index.block());
        if end > (block + 1) * index.block() {
            return Some(end - block * index.block());
        }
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
    /// The scan checks the bytes of the windows, of the read that saw the last change (A6W-40), and
    /// the spot (A6W-41) before it extends the scan before.
    pub(super) fn scan(&mut self) -> Vec<Cmd> {
        let mut cmds = self.cancel_reads();
        (self.again, self.pending) = (false, false);
        let known = self.scanned.value().as_ref().map(|scanned| Box::new(Scan { index: scanned.windows.index().clone(), sums: scanned.sums.clone(), stamp: scanned.stamp }));
        let windows = self.scanned.value().as_ref().map(|scanned| scanned.windows.held().into_iter().map(|held| held.bytes).collect::<Vec<_>>()).unwrap_or_default();
        let spot = known.as_ref().map(|known| self.spot(known.stamp.len));
        let held = windows.into_iter().chain(self.doubt.clone()).chain(spot).collect();
        let (ticket, old) = self.scanned.start();
        self.scans += 1;
        cmds.extend(Cmd::cancel(Task::Large(self.doc, Part::Index), old));
        cmds.push(Cmd::Large(LargeCmd::Index { doc: self.doc, ticket, path: self.path.clone(), known, held }));
        cmds
    }

    /// The bytes besides the windows that the next scan of a file of `len` bytes checks: the
    /// budget of the windows from `spot`, from the start again once `spot` reaches the end.
    pub(super) fn spot(&self, len: u64) -> Range<u64> {
        let start = if self.spot < len { self.spot } else { 0 };
        start..start.saturating_add(self.shape.budget).min(len)
    }

    pub(super) fn cancel_reads(&mut self) -> Vec<Cmd> {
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

    /// The read of the place for the view; once no read waits, the scan of a touch that waited
    /// for the reads (A6W-51).
    pub(super) fn want(&mut self) -> Vec<Cmd> {
        let cmds = self.place();
        if self.pending && cmds.is_empty() && self.idle() {
            return self.scan();
        }
        cmds
    }

    /// The read of the place for the view, unless a read of the place waits, or a read of the head
    /// or the tail that waits holds the whole view.
    fn place(&mut self) -> Vec<Cmd> {
        let (Some(view), false) = (self.view.clone(), self.reads[slot(Part::Place)].is_waiting()) else { return Vec::new() };
        let Some(scanned) = self.ready() else { return Vec::new() };
        let Some(read) = scanned.windows.want(view.clone()) else { return Vec::new() };
        let reach = self.reach(&view);
        let pinned = self.asked[..2].iter().flatten().any(|asked| reach.as_ref().is_some_and(|reach| asked.bytes.start <= reach.start && reach.end <= asked.bytes.end));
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
