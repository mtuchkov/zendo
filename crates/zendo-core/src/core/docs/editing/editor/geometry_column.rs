//! A column of the rows of the read view (DOC-2, BUDGET-1): the rows in chunks, so that the rows of
//! a window that render again go in and out of their chunks only, with no move of the rows after
//! them.
use std::borrow::Cow;
use std::fmt::{Debug, Formatter};
use std::ops::{Index, Range};
use std::{fmt, mem};

/// The rows of a chunk; a chunk with more than twice as many is split.
const CHUNK: usize = 1024;

/// `n` more rows moved by a split of a chunk: the tests count the work of a split, and the code
/// keeps no count (BUDGET-1).
fn moved(_n: usize) {
    #[cfg(test)]
    tests::moved(_n);
}

/// The rows that the splits of chunks on this thread moved so far (BUDGET-1).
#[cfg(test)]
pub(super) fn rows_moved() -> usize {
    tests::rows_moved()
}

/// Rows in chunks: an index finds its chunk by binary search.
#[derive(Clone)]
pub struct Column<T> {
    chunks: Vec<Vec<T>>,
    /// The index of the first row of each chunk.
    starts: Vec<usize>,
    len: usize,
}

impl<T> Default for Column<T> {
    fn default() -> Self {
        Column {
            chunks: Vec::new(),
            starts: Vec::new(),
            len: 0,
        }
    }
}

impl<T> Column<T> {
    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The chunk of the row `i` and its place there; the end of the last chunk for the end.
    fn locate(&self, i: usize) -> (usize, usize) {
        let c = self.starts.partition_point(|s| *s <= i).saturating_sub(1);
        (c, i - self.starts.get(c).copied().unwrap_or(0))
    }

    pub fn get(&self, i: usize) -> Option<&T> {
        (i < self.len)
            .then(|| self.locate(i))
            .map(|(c, k)| &self.chunks[c][k])
    }

    pub fn first(&self) -> Option<&T> {
        self.get(0)
    }

    pub fn last(&self) -> Option<&T> {
        self.len.checked_sub(1).and_then(|i| self.get(i))
    }

    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &T> + Clone {
        self.chunks.iter().flatten()
    }

    /// The rows `range`, with no look at the rows before them.
    pub fn range(&self, range: Range<usize>) -> impl Iterator<Item = &T> + Clone {
        let range = range.start.min(self.len)..range.end.min(self.len);
        let (c, k) = self.locate(range.start);
        self.chunks
            .get(c..)
            .unwrap_or_default()
            .iter()
            .flatten()
            .skip(k)
            .take(range.len())
    }

    /// The rows `range`: a copy only when they are in more than one chunk.
    pub fn slice(&self, range: Range<usize>) -> Cow<'_, [T]>
    where
        T: Clone,
    {
        let range = range.start.min(self.len)..range.end.min(self.len);
        let (c, k) = self.locate(range.start);
        match self
            .chunks
            .get(c)
            .and_then(|chunk| chunk.get(k..k + range.len()))
        {
            Some(rows) => Cow::Borrowed(rows),
            None => Cow::Owned(self.range(range).cloned().collect()),
        }
    }

    pub fn to_vec(&self) -> Vec<T>
    where
        T: Clone,
    {
        self.iter().cloned().collect()
    }

    /// The rows `range` replaced by `rows`: only the chunks of the range change, and the starts of
    /// the chunks after them (BUDGET-1).
    pub fn splice(&mut self, range: Range<usize>, rows: impl IntoIterator<Item = T>) {
        let new: Vec<T> = rows.into_iter().collect();
        if self.chunks.is_empty() {
            (self.chunks, self.starts) = (vec![Vec::new()], vec![0]);
        }
        let ((c0, k0), (c1, k1)) = (self.locate(range.start), self.locate(range.end));
        let tail = self.chunks[c1].split_off(k1);
        self.chunks.drain(c0 + 1..=c1);
        let chunk = &mut self.chunks[c0];
        chunk.truncate(k0);
        chunk.extend(new);
        chunk.extend(tail);
        self.rebalance(c0);
        self.restart(c0);
    }

    /// The chunk `c` joined with the next one when it holds few rows, split into chunks of `CHUNK`
    /// rows when it holds more than twice as many, or taken away when it is empty and not the only
    /// one.
    fn rebalance(&mut self, c: usize) {
        if self.chunks[c].len() < CHUNK / 4 && c + 1 < self.chunks.len() {
            let next = self.chunks.remove(c + 1);
            self.chunks[c].extend(next);
        }
        let n = self.chunks[c].len();
        if n == 0 && self.chunks.len() > 1 {
            self.chunks.remove(c);
            return;
        }
        if n <= 2 * CHUNK {
            return;
        }
        // Each row moves once: a split of the rest after each chunk would move the rows after it
        // again, in the square of the rows (BUDGET-1).
        let mut rest = mem::take(&mut self.chunks[c]).into_iter().peekable();
        let mut parts = Vec::new();
        while rest.peek().is_some() {
            parts.push(rest.by_ref().take(CHUNK).collect::<Vec<T>>());
        }
        moved(n);
        self.chunks.splice(c..=c, parts);
    }

    /// The starts of the chunks from the chunk `c` on, and the length.
    fn restart(&mut self, c: usize) {
        self.starts.resize(self.chunks.len(), 0);
        let c = c.min(self.chunks.len());
        let mut at = c
            .checked_sub(1)
            .map_or(0, |p| self.starts[p] + self.chunks[p].len());
        for (s, chunk) in self.starts[c..].iter_mut().zip(&self.chunks[c..]) {
            *s = at;
            at += chunk.len();
        }
        self.len = at;
    }
}

impl<T> From<Vec<T>> for Column<T> {
    fn from(rows: Vec<T>) -> Self {
        let mut c = Column::default();
        c.splice(0..0, rows);
        c
    }
}

impl<T> FromIterator<T> for Column<T> {
    fn from_iter<I: IntoIterator<Item = T>>(rows: I) -> Self {
        Column::from(rows.into_iter().collect::<Vec<T>>())
    }
}

impl<T> Index<usize> for Column<T> {
    type Output = T;

    fn index(&self, i: usize) -> &T {
        self.get(i).expect("a row of the column")
    }
}

impl<T: PartialEq> PartialEq for Column<T> {
    fn eq(&self, other: &Self) -> bool {
        self.len == other.len && self.iter().eq(other.iter())
    }
}

impl<T: Eq> Eq for Column<T> {}

impl<T: PartialEq> PartialEq<Vec<T>> for Column<T> {
    fn eq(&self, other: &Vec<T>) -> bool {
        self.len == other.len() && self.iter().eq(other.iter())
    }
}

impl<T: Debug> Debug for Column<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

#[path = "geometry_lines.rs"]
mod lines;
pub use crate::core::shared::row_texts::{Conts, Flags, Texts};

#[cfg(test)]
#[path = "geometry_column_tests.rs"]
mod tests;
