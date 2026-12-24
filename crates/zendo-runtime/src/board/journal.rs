//! The journal file of the board: each writer appends its lines in one write under the lock of
//! `journal.lock`, and a large journal is compacted under the same lock (ADR 0021).

use super::now_ms;
use crate::atomic;
use crate::core::shared::board::{Event, Line, State, compact};
#[cfg(test)]
use std::cell::RefCell;
use std::convert::Infallible;
use std::fs::{File, Metadata, OpenOptions};
use std::hash::DefaultHasher;
use std::io::{Read, Seek, SeekFrom, Write};
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
#[cfg(test)]
use std::sync::Arc;
#[cfg(test)]
use std::sync::atomic::{AtomicU64, Ordering};
#[cfg(not(unix))]
use std::time::UNIX_EPOCH;
use std::{fs, io};

/// A journal larger than this is compacted after a write.
pub const COMPACT_BYTES: u64 = 1 << 20;

#[derive(Clone, Debug)]
pub struct Journal {
    dir: PathBuf,
    /// The size over which a write compacts the journal.
    limit: u64,
    /// The time of the lines that it appends, and of the leases and the heartbeats that it judges.
    clock: Clock,
}

/// The clock of a journal: the time of the system, or in a unit test a time that the test sets, so
/// that the test does not depend on how fast the machine runs.
#[derive(Clone, Debug, Default)]
pub(crate) enum Clock {
    #[default]
    System,
    /// Milliseconds since the Unix epoch: the time stays until the test stores another.
    #[cfg(test)]
    Set(Arc<AtomicU64>),
}

impl Clock {
    /// The time now, in milliseconds since the Unix epoch.
    pub(crate) fn now(&self) -> u64 {
        match self {
            Clock::System => now_ms(),
            #[cfg(test)]
            Clock::Set(at) => at.load(Ordering::SeqCst),
        }
    }
}

impl Journal {
    pub fn at(dir: impl Into<PathBuf>) -> Journal {
        Journal {
            dir: dir.into(),
            limit: COMPACT_BYTES,
            clock: Clock::System,
        }
    }

    /// The same journal with the clock `clock`.
    #[cfg(test)]
    pub(crate) fn with_clock(self, clock: Clock) -> Journal {
        Journal { clock, ..self }
    }

    /// The time now on the clock of the journal.
    pub fn now(&self) -> u64 {
        self.clock.now()
    }

    /// The same journal, compacted over `limit` bytes.
    pub fn with_limit(self, limit: u64) -> Journal {
        Journal { limit, ..self }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn path(&self) -> PathBuf {
        self.dir.join("journal.jsonl")
    }

    /// The lock of every write. It is a file of its own: a compaction replaces the journal, and a
    /// writer that waits holds no handle of the old one.
    fn lock(&self) -> io::Result<File> {
        fs::create_dir_all(&self.dir)?;
        let f = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.dir.join("journal.lock"))?;
        f.lock()?;
        Ok(f)
    }

    /// Append `events` with the time now.
    pub fn append(&self, events: &[Event]) -> io::Result<Vec<Line>> {
        let at = self.now();
        self.append_lines(
            &events
                .iter()
                .cloned()
                .map(|ev| Line { at, ev })
                .collect::<Vec<_>>(),
        )
    }

    /// Append `lines` with their own times.
    pub fn append_lines(&self, lines: &[Line]) -> io::Result<Vec<Line>> {
        self.transact_lines(|_| Ok::<_, Infallible>(lines.to_vec()))
            .map(|r| r.unwrap_or_default())
    }

    /// Under the lock: fold the whole journal, let `decide` choose the events to append, and append
    /// them. A check and its write are one step, so two writers cannot both win (BOARD-28).
    pub fn transact<E>(
        &self,
        decide: impl FnOnce(&State) -> Result<Vec<Event>, E>,
    ) -> io::Result<Result<Vec<Line>, E>> {
        let at = self.now();
        self.transact_lines(|st| {
            decide(st).map(|ev| ev.into_iter().map(|ev| Line { at, ev }).collect())
        })
    }

    fn transact_lines<E>(
        &self,
        decide: impl FnOnce(&State) -> Result<Vec<Line>, E>,
    ) -> io::Result<Result<Vec<Line>, E>> {
        let lock = self.lock()?;
        let result = self.write_locked(decide);
        let _ = lock.unlock();
        result
    }

    fn write_locked<E>(
        &self,
        decide: impl FnOnce(&State) -> Result<Vec<Line>, E>,
    ) -> io::Result<Result<Vec<Line>, E>> {
        let mut f = OpenOptions::new()
            .create(true)
            .read(true)
            .append(true)
            .open(self.path())?;
        let mut text = String::new();
        f.read_to_string(&mut text)?;
        let lines = parse(&text).0;
        let lines = match decide(&State::fold(lines.clone())) {
            Ok(new) => new,
            Err(e) => return Ok(Err(e)),
        };
        let body: String = lines
            .iter()
            .map(|l| format!("{}\n", serde_json::to_string(l).unwrap_or_default()))
            .collect();
        f.write_all(body.as_bytes())?;
        f.flush()?;
        if text.len() as u64 + body.len() as u64 > self.limit {
            self.compact_locked(self.now())?;
        }
        Ok(Ok(lines))
    }

    /// Compact the journal now, under the lock (ADR 0021).
    pub fn compact(&self, now: u64) -> io::Result<()> {
        let lock = self.lock()?;
        let r = self.compact_locked(now);
        let _ = lock.unlock();
        r
    }

    fn compact_locked(&self, now: u64) -> io::Result<()> {
        let mut text = String::new();
        File::open(self.path())?.read_to_string(&mut text)?;
        let kept = compact::keep(parse(&text).0, now);
        atomic::write_with(&self.path(), |f| {
            kept.iter()
                .try_for_each(|l| writeln!(f, "{}", serde_json::to_string(l).unwrap_or_default()))
        })
    }

    /// All lines.
    pub fn read(&self) -> Vec<Line> {
        self.read_from(0).0
    }

    /// The whole lines after byte `offset`, and the offset after the last whole line.
    pub fn read_from(&self, offset: u64) -> (Vec<Line>, u64) {
        let Ok(mut f) = File::open(self.path()) else {
            return (Vec::new(), offset);
        };
        let mut text = String::new();
        if f.seek(SeekFrom::Start(offset)).is_err() || f.read_to_string(&mut text).is_err() {
            return (Vec::new(), offset);
        }
        let (lines, used) = parse(&text);
        (lines, offset + used as u64)
    }

    /// The lines after the place `at`, with the place after them and whether the journal starts
    /// again. The id, the length and the lines come from one open file, so a compaction of a
    /// peer during the read gives the lines and the place of one file (ADR 0021). It starts
    /// again, from the first line, when there is no place yet, or the file is another one, is
    /// shorter, or has another line before the place, as a file that took the id of an old one.
    pub fn read_since(&self, at: Option<Place>) -> (Place, bool, Vec<Line>) {
        let Ok(mut f) = File::open(self.path()) else {
            return (
                Place::default(),
                at.is_none_or(|p| p != Place::default()),
                Vec::new(),
            );
        };
        Self::reading();
        let Ok(m) = f.metadata() else {
            return (at.unwrap_or_default(), false, Vec::new());
        };
        let (file, len) = (id_of(&m), m.len());
        let kept = at.filter(|p| p.file == file && p.offset <= len && p.last_is_in(&mut f));
        let from = kept.map_or(0, |p| p.offset);
        let mut text = String::new();
        if f.seek(SeekFrom::Start(from)).is_err() || f.read_to_string(&mut text).is_err() {
            return (kept.unwrap_or_default(), false, Vec::new());
        }
        let (lines, used) = parse(&text);
        let start = text[..used.saturating_sub(1)]
            .rfind('\n')
            .map_or(0, |i| i + 1);
        let last = if used == 0 {
            kept.map_or((0, 0), |p| p.last)
        } else {
            ((used - start) as u64, hash(&text.as_bytes()[start..used]))
        };
        (
            Place {
                file,
                offset: from + used as u64,
                last,
            },
            kept.is_none(),
            lines,
        )
    }

    /// The file of the journal now: another one after a compaction. Its id and its size.
    pub fn stamp(&self) -> (u64, u64) {
        let Ok(m) = fs::metadata(self.path()) else {
            return (0, 0);
        };
        (id_of(&m), m.len())
    }

    /// The state of the whole journal.
    pub fn state(&self) -> State {
        State::fold(self.read())
    }
}

/// A place in the journal: the id of its file, the offset after the last whole line that was
/// read, and the length and the hash of that line, which tell a file that took the id of an old
/// one (ADR 0021).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Place {
    pub file: u64,
    pub offset: u64,
    last: (u64, u64),
}

impl Place {
    /// The line before the place in the open file `f` is the last line that was read.
    fn last_is_in(&self, f: &mut File) -> bool {
        let (len, sum) = self.last;
        let mut line = vec![0; len as usize];
        len == 0
            || (f
                .seek(SeekFrom::Start(self.offset.saturating_sub(len)))
                .is_ok()
                && f.read_exact(&mut line).is_ok()
                && hash(&line) == sum)
    }
}

/// The hash of a line of the journal, the same in each run.
fn hash(bytes: &[u8]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = DefaultHasher::new();
    bytes.hash(&mut h);
    h.finish()
}

/// The id of a file: another one after a compaction.
fn id_of(m: &Metadata) -> u64 {
    #[cfg(unix)]
    let id = MetadataExt::ino(m);
    #[cfg(not(unix))]
    let id = m
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_nanos() as u64);
    id
}

#[cfg(test)]
thread_local! {
    /// What the next read of the journal on this thread does between the place and the lines.
    static ON_READ: RefCell<Option<Box<dyn FnOnce()>>> = const { RefCell::new(None) };
}

impl Journal {
    /// The next read of the journal on this thread runs `step` after it knows the file of the
    /// journal and before it reads the lines: a test does the compaction of a peer there.
    #[cfg(test)]
    pub(crate) fn on_read(step: impl FnOnce() + 'static) {
        ON_READ.with(|s| *s.borrow_mut() = Some(Box::new(step)));
    }

    /// The point of a read between the open of the file and its lines, where a test acts.
    fn reading() {
        #[cfg(test)]
        if let Some(step) = ON_READ.with(|s| s.borrow_mut().take()) {
            step();
        }
    }
}

/// The lines of `text` up to its last new line, and the number of bytes that they take. A line
/// that does not parse is skipped.
fn parse(text: &str) -> (Vec<Line>, usize) {
    let used = text.rfind('\n').map_or(0, |i| i + 1);
    let lines = text[..used]
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    (lines, used)
}
