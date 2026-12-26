//! The ring of one document: a circular buffer of bytes that holds the place windows of the
//! document, the oldest first. A new window takes the place of the oldest ones when the ring has no
//! room for it; the windows of one document live in its own ring, so that the reads of one document
//! never push out the windows of another.
use std::borrow::Cow;
use std::collections::VecDeque;
use std::ops::Range;

/// The place windows of one document within `cap` bytes.
#[derive(Clone, Debug, Default)]
pub struct Ring {
    /// The bytes; it grows to `cap` at most, and then the new windows wrap round to its start.
    buf: Vec<u8>,
    cap: usize,
    /// The windows, the oldest first; they follow each other in `buf`, from the place of the oldest.
    windows: VecDeque<Slot>,
    /// The bytes of the windows.
    used: usize,
}

/// A window in the ring: the place of its first byte in `buf`, and the bytes of the file it holds.
#[derive(Clone, Debug)]
struct Slot {
    at: usize,
    bytes: Range<u64>,
}

impl Ring {
    /// An empty ring of `cap` bytes; it takes memory only as windows come.
    pub fn new(cap: usize) -> Self {
        Self {
            cap,
            ..Self::default()
        }
    }

    /// The bytes that the ring holds at most.
    pub fn cap(&self) -> usize {
        self.cap
    }

    /// Keeps `text`, the bytes of the file from `start`, as the newest window; the oldest windows
    /// give their room to it. A text longer than the ring is refused, and the ring is not changed;
    /// an empty text keeps no window, so that empty reads do not pile up in the list.
    pub fn push(&mut self, start: u64, text: &[u8]) -> bool {
        if text.len() > self.cap {
            return false;
        }
        if text.is_empty() {
            return true;
        }
        while self.cap - self.used < text.len() {
            self.windows
                .pop_front()
                .into_iter()
                .for_each(|slot| self.used -= len(&slot.bytes));
        }
        let at = self
            .windows
            .front()
            .map_or(0, |oldest| (oldest.at + self.used) % self.cap.max(1));
        let first = text.len().min(self.cap - at);
        self.write(at, &text[..first]);
        self.write(0, &text[first..]);
        self.windows.push_back(Slot {
            at,
            bytes: start..start + text.len() as u64,
        });
        self.used += text.len();
        true
    }

    fn write(&mut self, at: usize, text: &[u8]) {
        let need = at + text.len();
        if self.buf.len() < need {
            // The buffer doubles as `Vec` does, but never past `cap`.
            self.buf
                .reserve_exact(need.max(self.buf.len() * 2).min(self.cap) - self.buf.len());
            self.buf.resize(need, 0);
        }
        self.buf[at..at + text.len()].copy_from_slice(text);
    }

    /// The bytes of the file that the windows hold, the newest first.
    pub fn ranges(&self) -> impl Iterator<Item = Range<u64>> + '_ {
        self.windows.iter().rev().map(|slot| slot.bytes.clone())
    }

    /// The bytes `bytes` of the file from the newest window that holds them all, in two parts: the
    /// second is empty unless they wrap round the end of the buffer.
    pub fn parts(&self, bytes: Range<u64>) -> Option<[&[u8]; 2]> {
        let slot = self
            .windows
            .iter()
            .rev()
            .find(|slot| slot.bytes.start <= bytes.start && bytes.end <= slot.bytes.end)?;
        let from = (slot.at + (bytes.start - slot.bytes.start) as usize) % self.cap.max(1);
        let first = len(&bytes).min(self.cap - from);
        Some([
            &self.buf[from..from + first],
            &self.buf[..len(&bytes) - first],
        ])
    }

    /// The bytes `bytes` of the file from the newest window that holds them all; a copy only when
    /// they wrap round the end of the buffer.
    pub fn slice(&self, bytes: Range<u64>) -> Option<Cow<'_, [u8]>> {
        let [first, second] = self.parts(bytes)?;
        Some(if second.is_empty() {
            Cow::Borrowed(first)
        } else {
            Cow::Owned([first, second].concat())
        })
    }

    /// The memory of the buffer: at most `cap`.
    pub fn held(&self) -> usize {
        self.buf.capacity()
    }
}

fn len(bytes: &Range<u64>) -> usize {
    (bytes.end - bytes.start) as usize
}

#[cfg(test)]
#[path = "ring_tests.rs"]
mod tests;
