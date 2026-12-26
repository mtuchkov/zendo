//! The text of lines from the windows that hold them. The index says only in which block the
//! newline before a line is: the start of a line is found in the text of that block, and its end
//! in the text after its start; a walk over lines in a row takes the start of each line from the
//! end of the line before it, so that it reads each byte once.
use std::borrow::Cow;
use std::ops::Range;

use super::{Kind, Windows};
use std::cell;

thread_local! {
    /// The lines and the bytes of the windows that the looks of this thread went over: a test
    /// counts the work of a key (BUDGET-1).
    static LOOKED: cell::Cell<u64> = const { cell::Cell::new(0) };
}

/// The lines and the bytes of the windows that the looks of this thread went over so far. A count
/// is no state of the application: it changes no result.
pub fn looked() -> u64 {
    LOOKED.get()
}

fn look(bytes: u64) {
    LOOKED.set(LOOKED.get() + bytes);
}

/// A line as the windows hold it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line<'a> {
    /// The whole line, without its terminator.
    Held(Cow<'a, str>),
    /// The start of a line that is longer than the window that holds it.
    Cut(Cow<'a, str>),
    /// No window holds the start of the line: a read of it has not ended yet.
    NotRead,
    /// The line is past the end of the document.
    Past,
}

/// Where a window holds a line: from its start to `end`, its end when `whole`.
struct Found {
    kind: Kind,
    start: u64,
    end: u64,
    whole: bool,
}

impl Windows {
    /// The text of `line`.
    pub fn line(&self, line: usize) -> Line<'_> {
        self.lines(line..line + 1).next().unwrap_or(Line::Past)
    }

    /// The text of each line of `lines`, in a row.
    pub fn lines(&self, lines: Range<usize>) -> impl Iterator<Item = Line<'_>> + '_ {
        let past = self.index.lines();
        self.walk(lines).map(move |(line, found)| match found {
            Some(found) => self.text_of(&found),
            None if line >= past => Line::Past,
            None => Line::NotRead,
        })
    }

    /// Whether the windows hold `line` as well as a window can: whole, or, for a line longer than
    /// the ring, its start as far as a read of the ring reaches. A line past the end is never held.
    pub fn has(&self, line: usize) -> bool {
        self.had(line..line + 1).all(|had| had.is_some())
    }

    /// `has` for each line of `lines`, in a row, with the kind of the window that holds it.
    pub(super) fn had(&self, lines: Range<usize>) -> impl Iterator<Item = Option<Kind>> + '_ {
        self.walk(lines).map(|(line, found)| {
            found
                .filter(|found| found.whole || found.end >= self.best_reach(line))
                .map(|found| found.kind)
        })
    }

    /// Whether a window holds `line` whole, or its start up to the byte `end` at least.
    pub(super) fn got(&self, line: usize, end: u64) -> bool {
        self.find(line, None)
            .is_some_and(|found| found.whole || found.end >= end)
    }

    /// Each line of `lines` with where a window holds it.
    fn walk(&self, lines: Range<usize>) -> impl Iterator<Item = (usize, Option<Found>)> + '_ {
        lines.scan(None, move |next: &mut Option<u64>, line| {
            look(1);
            let found = self.find(line, next.take());
            *next = found
                .as_ref()
                .filter(|found| found.whole)
                .map(|found| found.end);
            Some((line, found))
        })
    }

    /// Where the window that holds the most of `line` holds it; `start` is the start of the line
    /// when the line before it told it.
    fn find(&self, line: usize, start: Option<u64>) -> Option<Found> {
        if line >= self.index.lines() {
            return None;
        }
        let start = start.or_else(|| self.start_of(line))?;
        let (kind, window) = self.holding(start)?;
        let [first, second] = self.parts(kind, start..window.end)?;
        let found = match first.iter().chain(second).position(|&byte| byte == b'\n') {
            Some(at) => Found {
                kind,
                start,
                end: start + at as u64 + 1,
                whole: true,
            },
            None => Found {
                kind,
                start,
                end: window.end,
                whole: window.end == self.index.bytes(),
            },
        };
        look(found.end - start);
        Some(found)
    }

    /// The start of `line`, after its newline before it in the text of the block that holds it.
    fn start_of(&self, line: usize) -> Option<u64> {
        let Some(block) = self.index.newline_block(line) else {
            return (line == 0).then_some(0);
        };
        let from = block * self.index.block();
        let nth = line - self.index.line_at_block(block)?;
        let (kind, window) = self.holding(from)?;
        let [first, second] = self.parts(kind, from..window.end)?;
        let newline = first
            .iter()
            .chain(second)
            .enumerate()
            .filter(|(_, byte)| **byte == b'\n')
            .nth(nth.checked_sub(1)?);
        look(newline.map_or(window.end - from, |(at, _)| at as u64 + 1));
        newline.map(|(at, _)| from + at as u64 + 1)
    }

    /// The window that holds `byte` and reaches the farthest after it.
    fn holding(&self, byte: u64) -> Option<(Kind, Range<u64>)> {
        self.ranges()
            .filter(|(_, bytes)| bytes.start <= byte && byte < bytes.end)
            .max_by_key(|(_, bytes)| bytes.end)
    }

    /// The end of what a read of the ring for `line` holds of it.
    fn best_reach(&self, line: usize) -> u64 {
        let start = self
            .index
            .newline_block(line)
            .map_or(0, |block| block * self.index.block());
        self.forward(start, self.index.bytes(), self.cap(Kind::Place))
            .end
    }

    fn text_of(&self, found: &Found) -> Line<'_> {
        let Some(bytes) = self.slice(found.kind, found.start..found.end) else {
            return Line::NotRead;
        };
        if found.whole {
            Line::Held(text(bytes, whole_line))
        } else {
            Line::Cut(text(bytes, cut_line))
        }
    }

    /// The bytes `bytes` from a window of `kind` that holds them all, in two parts.
    fn parts(&self, kind: Kind, bytes: Range<u64>) -> Option<[&[u8]; 2]> {
        let pinned = match kind {
            Kind::Head => self.head.as_ref(),
            Kind::Tail => self.tail.as_ref(),
            Kind::Place => return self.places.parts(bytes),
        }?;
        let from = usize::try_from(bytes.start.checked_sub(pinned.start)?).ok()?;
        let to = from + usize::try_from(bytes.end - bytes.start).ok()?;
        Some([pinned.text.get(from..to)?, &[]])
    }

    /// The bytes `bytes` from a window of `kind` that holds them all.
    fn slice(&self, kind: Kind, bytes: Range<u64>) -> Option<Cow<'_, [u8]>> {
        match kind {
            Kind::Place => self.places.slice(bytes),
            _ => self
                .parts(kind, bytes)
                .map(|[first, _]| Cow::Borrowed(first)),
        }
    }
}

/// The text of the bytes of a line, without what `keep` cuts off their end; a byte that is not
/// UTF-8 shows as the replacement character.
fn text(bytes: Cow<'_, [u8]>, keep: fn(&[u8]) -> usize) -> Cow<'_, str> {
    match bytes {
        Cow::Borrowed(b) => String::from_utf8_lossy(&b[..keep(b)]),
        Cow::Owned(b) => Cow::Owned(String::from_utf8_lossy(&b[..keep(&b)]).into_owned()),
    }
}

/// A whole line without its terminator: `\n` or `\r\n`; the last line of a document without a
/// final newline has none.
fn whole_line(b: &[u8]) -> usize {
    b.strip_suffix(b"\n").map_or(b.len(), |rest| {
        rest.strip_suffix(b"\r").unwrap_or(rest).len()
    })
}

/// The start of a line without a char that the end of the window cuts, and without a `\r` at its
/// end, which may be the start of its terminator.
fn cut_line(b: &[u8]) -> usize {
    let b = &b[..whole_chars(b)];
    b.strip_suffix(b"\r").unwrap_or(b).len()
}

/// The length of `b` without the start of a UTF-8 char that its end cuts.
fn whole_chars(b: &[u8]) -> usize {
    let Some(back) = b.iter().rev().take(4).position(|byte| byte & 0xc0 != 0x80) else {
        return b.len();
    };
    let lead = b.len() - 1 - back;
    let need = match b[lead] {
        0xf0.. => 4,
        0xe0.. => 3,
        0xc0.. => 2,
        _ => 1,
    };
    if lead + need > b.len() { lead } else { b.len() }
}
