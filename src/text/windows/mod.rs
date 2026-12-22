//! The windows of a document (A6b, draft): the text of a large document is not all in memory.
//! Three windows of it are: the head, the start of the file; the tail, its end; and the place,
//! the lines round the view, each with a margin, together within a budget of bytes. The rest stays
//! on disk, and the sparse line index says in which blocks of the file each line is.
//!
//! The model does no IO: it says which bytes to read (`Read`), in whole blocks of the index, and
//! takes the text of a read that ended (`take`); the lines in that text are found when they are
//! looked at (`look`). The head and the tail stay in their pinned windows; the place windows cycle in
//! the ring of the document (`ring`). The edits of the document are a piece list over the lines of
//! the file and the lines that the edits added (`edits`).
mod edits;
mod index;
mod look;
mod plan;
mod ring;

use std::ops::Range;

pub use edits::{Edits, Piece, Source};
pub use index::{BLOCK, LineIndex};
pub use look::Line;
#[cfg(test)]
pub use look::looked;
use ring::Ring;

/// The bytes that the windows of one document hold at most: 10 MiB.
pub const BUDGET: u64 = 10 << 20;

/// The lines of the margin round the view, and twice the lines of the head and of the tail.
pub const MARGIN: usize = 500;

/// The size of the windows of a document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shape {
    /// The bytes of all the windows of the document together.
    pub budget: u64,
    /// The lines of the margin on each side of the view.
    pub margin: usize,
}

impl Default for Shape {
    fn default() -> Self {
        Self {
            budget: BUDGET,
            margin: MARGIN,
        }
    }
}

/// Which window a read fills.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Head,
    Tail,
    Place,
}

/// A read for a window: the bytes of the file to read, from a block start.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Read {
    pub kind: Kind,
    pub bytes: Range<u64>,
}

/// A window that the document holds: its bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    pub kind: Kind,
    pub bytes: Range<u64>,
}

/// Why `take` keeps nothing of a read: the text does not fit the read, or the read does not fit
/// the document as the index knows it, or the window.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    /// The text has another length than the bytes of the read: the file changed.
    Length { read: u64, text: u64 },
    /// The read does not start at a block start or ends past the end of the document.
    Place,
    /// The read is longer than its window.
    Size,
}

/// A pinned window: the head or the tail.
#[derive(Clone, Debug)]
struct Pinned {
    start: u64,
    text: Vec<u8>,
}

impl Pinned {
    fn bytes(&self) -> Range<u64> {
        self.start..self.start + self.text.len() as u64
    }
}

/// The windows of one document.
#[derive(Clone, Debug)]
pub struct Windows {
    index: LineIndex,
    shape: Shape,
    head: Option<Pinned>,
    tail: Option<Pinned>,
    places: Ring,
}

impl Windows {
    /// The windows of the document of `index`, none held yet: `first_reads` says what to read.
    pub fn new(index: LineIndex, shape: Shape) -> Self {
        let pinned = shape.budget / 8;
        let places = Ring::new(usize::try_from(shape.budget - 2 * pinned).unwrap_or(usize::MAX));
        Self {
            index,
            shape,
            head: None,
            tail: None,
            places,
        }
    }

    /// The line index of the document.
    pub fn index(&self) -> &LineIndex {
        &self.index
    }

    /// The bytes that the head and the tail hold each at most.
    fn pinned_cap(&self) -> u64 {
        self.shape.budget / 8
    }

    /// The bytes that a window of `kind` holds at most.
    pub(super) fn cap(&self, kind: Kind) -> u64 {
        match kind {
            Kind::Head | Kind::Tail => self.pinned_cap(),
            Kind::Place => self.places.cap() as u64,
        }
    }

    /// Keeps `text`, the bytes that `read` read. The head and the tail replace the window of their
    /// kind; a place window goes into the ring and pushes out the oldest place windows.
    pub fn take(&mut self, read: &Read, mut text: Vec<u8>) -> Result<(), Refused> {
        let length = read.bytes.end.saturating_sub(read.bytes.start);
        if text.len() as u64 != length {
            return Err(Refused::Length {
                read: length,
                text: text.len() as u64,
            });
        }
        if read.bytes.end > self.index.bytes()
            || !read.bytes.start.is_multiple_of(self.index.block())
        {
            return Err(Refused::Place);
        }
        if length > self.cap(read.kind) {
            return Err(Refused::Size);
        }
        let start = read.bytes.start;
        if read.kind == Kind::Place {
            self.places.push(start, &text);
            return Ok(());
        }
        // A pinned window keeps the text itself: no spare room past the budget.
        text.shrink_to_fit();
        *if read.kind == Kind::Head {
            &mut self.head
        } else {
            &mut self.tail
        } = Some(Pinned { start, text });
        Ok(())
    }

    /// The windows of all kinds, with their bytes: the head, the tail, then the places, the newest
    /// first.
    pub(super) fn ranges(&self) -> impl Iterator<Item = (Kind, Range<u64>)> + '_ {
        let pinned = [(Kind::Head, &self.head), (Kind::Tail, &self.tail)]
            .into_iter()
            .filter_map(|(kind, window)| Some((kind, window.as_ref()?.bytes())));
        pinned.chain(self.places.ranges().map(|bytes| (Kind::Place, bytes)))
    }

    /// The bytes that the ring takes before it pushes out its oldest window.
    pub fn room(&self) -> u64 {
        self.places.cap().saturating_sub(
            self.places
                .ranges()
                .map(|bytes| (bytes.end - bytes.start) as usize)
                .sum(),
        ) as u64
    }

    /// The index of the file after an append (A6W-20): the windows stay, as their bytes are still
    /// the bytes of the file, and the tail goes, as the end moved. An index of another block, or of
    /// fewer bytes, is refused.
    pub fn grow(&mut self, index: LineIndex) -> bool {
        if index.block() != self.index.block() || index.bytes() < self.index.bytes() {
            return false;
        }
        (self.index, self.tail) = (index, None);
        true
    }

    /// The windows that the document holds.
    pub fn held(&self) -> Vec<Held> {
        self.ranges()
            .map(|(kind, bytes)| Held { kind, bytes })
            .collect()
    }

    /// The memory that the text of the windows takes: never more than the budget. The index takes
    /// its own, eight bytes a block (`LineIndex::held`).
    pub fn memory(&self) -> u64 {
        let pinned = [&self.head, &self.tail]
            .into_iter()
            .flatten()
            .map(|window| window.text.capacity() as u64)
            .sum::<u64>();
        pinned + self.places.held() as u64
    }
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
