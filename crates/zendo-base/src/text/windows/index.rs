//! The line index of a document: sparse, one checkpoint for each block of the file, built chunk by
//! chunk, so that one streaming scan of the file builds it without the whole file in memory.
//!
//! The checkpoint of a block is the number of newlines before it, which is the number of the line
//! that holds its first byte: eight bytes for each block (64 KiB by default), whatever the length
//! of the lines. The index says in which blocks the bytes of lines are; where a line starts and
//! ends inside a block, only the text of the block says (`look`).
use std::mem;
use std::ops::Range;

/// The bytes of a block of the index by default.
pub const BLOCK: u64 = 64 << 10;

/// The sparse line index of one document; `Default` is the index of an empty document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineIndex {
    /// The bytes of a block.
    block: u64,
    /// The newlines before each block that the index has seen.
    before: Vec<u64>,
    /// The newlines of the document.
    newlines: u64,
    /// The bytes of the document that the index has seen.
    len: u64,
    /// The last byte of the document is not a newline: its last line has no newline.
    open: bool,
}

impl Default for LineIndex {
    fn default() -> Self {
        Self::new(BLOCK)
    }
}

impl LineIndex {
    /// The index of an empty document, with blocks of `block` bytes (at least one).
    pub fn new(block: u64) -> Self {
        Self {
            block: block.max(1),
            before: Vec::new(),
            newlines: 0,
            len: 0,
            open: false,
        }
    }

    /// Adds the next bytes of the document. A chunk may end anywhere, also between `\r` and `\n`.
    pub fn push(&mut self, chunk: &[u8]) {
        let mut rest = chunk;
        while !rest.is_empty() {
            if self.len.is_multiple_of(self.block) {
                self.before.push(self.newlines);
            }
            let room = usize::try_from(self.block - self.len % self.block).unwrap_or(usize::MAX);
            let (part, after) = rest.split_at(room.min(rest.len()));
            self.newlines += part.iter().filter(|byte| **byte == b'\n').count() as u64;
            self.len += part.len() as u64;
            self.open = part.last() != Some(&b'\n');
            rest = after;
        }
    }

    /// The bytes of a block.
    pub fn block(&self) -> u64 {
        self.block
    }

    /// The bytes of the document.
    pub fn bytes(&self) -> u64 {
        self.len
    }

    /// The lines of the document, as `str::lines` counts them: a final newline makes no line.
    pub fn lines(&self) -> usize {
        usize::try_from(self.newlines).unwrap_or(usize::MAX) + usize::from(self.open)
    }

    /// The bytes, in whole blocks, that hold `lines`: from the block of the newline before the
    /// first line (the first block for line 0) to the block of the newline after the last line,
    /// or to the end of the document; `None` for no line or a line past the end.
    pub fn reach(&self, lines: Range<usize>) -> Option<Range<u64>> {
        if lines.is_empty() || lines.end > self.lines() {
            return None;
        }
        let start = self
            .newline_block(lines.start)
            .map_or(0, |block| block * self.block);
        let end = self
            .newline_block(lines.end)
            .map_or(self.len, |block| ((block + 1) * self.block).min(self.len));
        Some(start..end)
    }

    /// The block that holds newline number `n`, counted from 1: the newline before line `n`.
    pub fn newline_block(&self, n: usize) -> Option<u64> {
        let n = n as u64;
        (n > 0 && n <= self.newlines)
            .then(|| self.before.partition_point(|&before| before < n) as u64 - 1)
    }

    /// The number of the line that holds the first byte of `block`: the newlines before it.
    pub fn line_at_block(&self, block: u64) -> Option<usize> {
        self.before
            .get(usize::try_from(block).ok()?)
            .map(|&before| before as usize)
    }

    /// Gives back the room that the growth of the index left over, at the end of a scan.
    pub fn shrink_to_fit(&mut self) {
        self.before.shrink_to_fit();
    }

    /// The bytes that the index holds in memory: eight for each block.
    pub fn held(&self) -> usize {
        self.before.capacity() * mem::size_of::<u64>()
    }
}

#[cfg(test)]
#[path = "index_tests.rs"]
mod tests;
