//! A large document whose text stays on disk (A6b draft, the read off the loop): the owner of the
//! windows of one document (`text::windows`). It asks the runtime for one streaming scan of the
//! file for the line index, then for the reads of the head and the tail, and for the read of the
//! place round the view; each read is a command with a ticket, off the loop. Each window kind
//! keeps only the answer of its latest request (TICKET-1), and a new request cancels the task of
//! the one that it replaces (TICKET-6). Until a read answers, a line that no window holds is a
//! "loading" row.
//!
//! The scan gives the size and the time of change of the file, and each read names them: a file
//! that changed after the scan answers `Failure::Changed`, as does a read that ends short, and the
//! owner then forgets its windows and scans the file again (A6W-2). A late read of an old view is
//! dropped by its ticket, so it never pushes the window of the view now out of the ring (A6W-3).
//! A line past the end gives no row, and a line not read yet a `Loading` row (A6W-9). The text of
//! a read is copied into the ring on the loop: the ring is one buffer of the model, which a thread
//! of the runtime cannot write (MODEL-2).
use std::borrow::Cow;
use std::ops::Range;
use std::path::PathBuf;
use std::time::SystemTime;

use crate::core::app::{Cmd, Task};
use crate::core::shared::{Latest, Ticket};
use crate::text::windows::{Kind, Line, LineIndex, Read, Refused, Shape, Windows};

/// The request of a document whose task a cancel names: the scan, or the read of a window kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Index,
    Head,
    Tail,
    Place,
}

impl From<Kind> for Part {
    fn from(kind: Kind) -> Self {
        match kind {
            Kind::Head => Part::Head,
            Kind::Tail => Part::Tail,
            Kind::Place => Part::Place,
        }
    }
}

/// The file as a scan saw it: its bytes, the time of its last change, and its inode where the
/// system has one, which a file put in its place by a rename changes (A6W-2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stamp {
    pub len: u64,
    pub modified: Option<SystemTime>,
    pub inode: Option<u64>,
}

/// Why a scan or a read gave no text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The file is not the file of the scan: another size or time of change, or a short read.
    Changed,
    /// The file does not read, with the words of the error.
    Failed(String),
}

/// What the owner of a large document asks the runtime: it answers with a `LargeMsg`.
#[derive(Clone, Debug)]
pub enum LargeCmd {
    /// Scan the file `path` once, as a stream, for its line index and its stamp.
    Index { doc: u64, ticket: Ticket, path: PathBuf },
    /// Read the bytes of `read` of the file `path`, and only them, if the file still has `stamp`.
    Read { doc: u64, ticket: Ticket, path: PathBuf, read: Read, stamp: Stamp },
}

/// The answer of a `LargeCmd`, with its document and ticket.
#[derive(Debug)]
pub enum LargeMsg {
    Indexed { doc: u64, ticket: Ticket, answer: Result<(LineIndex, Stamp), Failure> },
    Read { doc: u64, ticket: Ticket, read: Read, answer: Result<Vec<u8>, Failure> },
}

impl LargeCmd {
    /// The task of the command, which a cancel names: the document, the part and the ticket.
    pub fn task(&self) -> (Task, Ticket) {
        match self {
            LargeCmd::Index { doc, ticket, .. } => (Task::Large(*doc, Part::Index), *ticket),
            LargeCmd::Read { doc, ticket, read, .. } => (Task::Large(*doc, read.kind.into()), *ticket),
        }
    }

    /// The answer of the command when it did not run to its end, with the words `error`.
    pub fn failed(self, error: String) -> LargeMsg {
        match self {
            LargeCmd::Index { doc, ticket, .. } => LargeMsg::Indexed { doc, ticket, answer: Err(Failure::Failed(error)) },
            LargeCmd::Read { doc, ticket, read, .. } => LargeMsg::Read { doc, ticket, read, answer: Err(Failure::Failed(error)) },
        }
    }
}

impl LargeMsg {
    /// The document that the answer is for.
    pub fn doc(&self) -> u64 {
        match self {
            LargeMsg::Indexed { doc, .. } | LargeMsg::Read { doc, .. } => *doc,
        }
    }
}

/// A line of the view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Row<'a> {
    /// The whole line, without its terminator.
    Text(Cow<'a, str>),
    /// The start of a line that is longer than its window.
    Cut(Cow<'a, str>),
    /// No window holds the line yet: its read waits or is still to ask.
    Loading,
}

/// The windows over the index of one scan, and the stamp of the file at that scan.
#[derive(Debug)]
struct Scanned {
    windows: Windows,
    stamp: Stamp,
}

/// The place of a window kind in the arrays of the reads.
fn slot(kind: Kind) -> usize {
    match kind {
        Kind::Head => 0,
        Kind::Tail => 1,
        Kind::Place => 2,
    }
}

const KINDS: [Kind; 3] = [Kind::Head, Kind::Tail, Kind::Place];

/// The owner of the windows of one large document.
#[derive(Debug)]
pub struct Large {
    doc: u64,
    path: PathBuf,
    shape: Shape,
    /// The windows of the latest scan; none while it waits or after it failed.
    scanned: Latest<Option<Scanned>>,
    /// The reads of the head, the tail and the place: each takes its latest answer only.
    reads: [Latest<()>; 3],
    /// The read of each kind that waits, so that a view does not ask twice for the same bytes.
    asked: [Option<Read>; 3],
    /// The lines that the view showed last: the place to read when a scan ends.
    view: Option<Range<usize>>,
    /// The words of the last failure of a scan or a read.
    failed: Option<String>,
}

impl Large {
    /// The owner of the document `doc` at `path`, and the command of its scan.
    pub fn open(doc: u64, path: PathBuf, shape: Shape) -> (Self, Vec<Cmd>) {
        let reads = [Latest::new(()), Latest::new(()), Latest::new(())];
        let mut large = Self { doc, path, shape, scanned: Latest::new(None), reads, asked: [None, None, None], view: None, failed: None };
        let cmds = large.scan();
        (large, cmds)
    }

    pub fn doc(&self) -> u64 {
        self.doc
    }

    /// The lines of the document, once its scan ended.
    pub fn lines(&self) -> Option<usize> {
        self.scanned.value().as_ref().map(|scanned| scanned.windows.index().lines())
    }

    /// The words of the last failure, until a scan ends well.
    pub fn failed(&self) -> Option<&str> {
        self.failed.as_deref()
    }

    /// The view shows `view`, a span of lines: the read of the lines that no window holds.
    pub fn show(&mut self, view: Range<usize>) -> Vec<Cmd> {
        self.view = Some(view.clone());
        self.want(view)
    }

    /// A line of the view for each line of `view` in the document; each line before the scan
    /// ends is loading, and a line past the end has no row.
    pub fn rows(&self, view: Range<usize>) -> Vec<Row<'_>> {
        let Some(scanned) = self.scanned.value() else { return view.map(|_| Row::Loading).collect() };
        let row = |line| match line {
            Line::Held(text) => Some(Row::Text(text)),
            Line::Cut(text) => Some(Row::Cut(text)),
            Line::NotRead => Some(Row::Loading),
            Line::Past => None,
        };
        scanned.windows.lines(view).map_while(row).collect()
    }

    /// An answer of the runtime: only the answer of the latest request of its part counts.
    pub fn update(&mut self, msg: LargeMsg) -> Vec<Cmd> {
        match msg {
            LargeMsg::Indexed { ticket, answer, .. } => self.indexed(ticket, answer),
            LargeMsg::Read { ticket, read, answer, .. } => self.read(ticket, read, answer),
        }
    }

    /// The document closes: the tasks of its requests that wait are cancelled (TICKET-7).
    pub fn close(&mut self) -> Vec<Cmd> {
        let mut cmds = self.cancel_reads();
        cmds.extend(Cmd::cancel(Task::Large(self.doc, Part::Index), self.scanned.cancel()));
        cmds
    }

    /// A new scan of the file: the windows of the old one go, and so do the requests that wait.
    fn scan(&mut self) -> Vec<Cmd> {
        let mut cmds = self.cancel_reads();
        *self.scanned.edit() = None;
        let (ticket, old) = self.scanned.start();
        cmds.extend(Cmd::cancel(Task::Large(self.doc, Part::Index), old));
        cmds.push(Cmd::Large(LargeCmd::Index { doc: self.doc, ticket, path: self.path.clone() }));
        cmds
    }

    fn cancel_reads(&mut self) -> Vec<Cmd> {
        self.asked = [None, None, None];
        let doc = self.doc;
        KINDS.into_iter().filter_map(|kind| Cmd::cancel(Task::Large(doc, kind.into()), self.reads[slot(kind)].cancel())).collect()
    }

    /// The command of `read`, and the cancel of the read of its kind that it replaces.
    fn ask(&mut self, read: Read) -> Vec<Cmd> {
        let Some(stamp) = self.scanned.value().as_ref().map(|scanned| scanned.stamp) else { return Vec::new() };
        let (ticket, old) = self.reads[slot(read.kind)].start();
        self.asked[slot(read.kind)] = Some(read.clone());
        let cancel = Cmd::cancel(Task::Large(self.doc, read.kind.into()), old);
        cancel.into_iter().chain([Cmd::Large(LargeCmd::Read { doc: self.doc, ticket, path: self.path.clone(), read, stamp })]).collect()
    }

    /// The read of the place for `view`, unless the read of the same bytes waits, or a read of the
    /// head or the tail that waits holds the whole view.
    fn want(&mut self, view: Range<usize>) -> Vec<Cmd> {
        let Some(scanned) = self.scanned.value() else { return Vec::new() };
        let Some(read) = scanned.windows.want(view.clone()) else { return Vec::new() };
        let lines = scanned.windows.index().lines();
        let reach = scanned.windows.index().reach(view.start.min(lines)..view.end.min(lines));
        let pinned = self.asked[..2].iter().flatten().any(|asked| reach.as_ref().is_some_and(|reach| asked.bytes.start <= reach.start && reach.end <= asked.bytes.end));
        if pinned || self.asked[slot(Kind::Place)].as_ref() == Some(&read) {
            return Vec::new();
        }
        self.ask(read)
    }

    fn indexed(&mut self, ticket: Ticket, answer: Result<(LineIndex, Stamp), Failure>) -> Vec<Cmd> {
        let shape = self.shape;
        let (scanned, failure) = match answer {
            Ok((index, stamp)) => (Some(Scanned { windows: Windows::new(index, shape), stamp }), None),
            Err(failure) => (None, Some(failure)),
        };
        if !self.scanned.resolve(ticket, scanned) {
            return Vec::new();
        }
        if let Some(failure) = failure {
            return self.fail(failure);
        }
        self.failed = None;
        let first = self.scanned.value().as_ref().map(|scanned| scanned.windows.first_reads()).unwrap_or_default();
        let mut cmds: Vec<Cmd> = first.into_iter().flat_map(|read| self.ask(read)).collect();
        cmds.extend(self.view.clone().map(|view| self.want(view)).unwrap_or_default());
        cmds
    }

    fn read(&mut self, ticket: Ticket, read: Read, answer: Result<Vec<u8>, Failure>) -> Vec<Cmd> {
        if !self.reads[slot(read.kind)].resolve(ticket, ()) {
            return Vec::new();
        }
        self.asked[slot(read.kind)] = None;
        let taken = answer.and_then(|text| match self.scanned.edit().as_mut().map(|scanned| scanned.windows.take(&read, text)) {
            Some(Err(Refused::Length { .. })) => Err(Failure::Changed),
            Some(Err(refused)) => Err(Failure::Failed(format!("the read of the bytes {:?} does not fit the windows: {refused:?}", read.bytes))),
            Some(Ok(())) | None => Ok(()),
        });
        taken.err().map(|failure| self.fail(failure)).unwrap_or_default()
    }

    /// A changed file is scanned again; any other failure is kept for the view to tell.
    fn fail(&mut self, failure: Failure) -> Vec<Cmd> {
        match failure {
            Failure::Changed => self.scan(),
            Failure::Failed(words) => {
                self.failed = Some(words);
                Vec::new()
            }
        }
    }
}

#[cfg(test)]
#[path = "large_tests.rs"]
mod tests;
