//! The text of a run of code that the highlight parses (DOC-3, ASYNC-4): a snapshot of its lines in
//! chunks of `CHUNK` lines, which the model keeps for a code file and each ask carries. The runtime
//! has no other text: a parse takes the lines of each chunk from the snapshot of its ask, and puts
//! its kinds under the hash of the same chunk of the same snapshot.
use super::{Arc, CHUNK, Mark, Range};
use crate::text::memo;
use std::fmt;
use std::fmt::{Debug, Formatter};

/// The text of a run as chunks of `CHUNK` lines, a snapshot that the model and its asks share
/// (DOC-3, ASYNC-4): the hash of the lines of each chunk, and the lines themselves, each chunk in one
/// shared string with a line feed after each line, which is also what the hash reads. An edit makes again only the chunks that it
/// changed; an ask clones the `Arc` of the whole.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Chunks {
    pub(super) hashes: Vec<u64>,
    pub(super) lines: Vec<Arc<String>>,
}

/// The text of a run that an ask carries, shared.
pub type Text = Arc<Chunks>;

impl Debug for Chunks {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "Chunks({})", self.hashes.len())
    }
}

/// The text of the lines `lines`, each with a line feed after it.
fn joined(lines: &[(String, Mark)]) -> String {
    let mut text = String::with_capacity(lines.iter().map(|(l, _)| l.len() + 1).sum());
    lines.iter().for_each(|(l, _)| {
        text.push_str(l);
        text.push('\n');
    });
    text
}

/// The text of the lines `lines` of a chunk and its hash: the one path of the hash of a chunk, for
/// the ask (`Chunks::redo`) and for the view (`chunk_hash`), so that the view finds the chunks
/// that the ask made (D26-20).
pub(super) fn chunk_text(lines: &[(String, Mark)]) -> (String, u64) {
    let text = joined(lines);
    let hash = memo::stamp_text(&text);
    (text, hash)
}

impl Chunks {
    /// The chunks of the lines `lines` of a run, up to the chunk of the line `upto`.
    pub fn of(lines: &[(String, Mark)], upto: usize) -> Chunks {
        let mut chunks = Chunks::default();
        let n = upto.min(lines.len().saturating_sub(1)) / CHUNK + 1;
        chunks.redo(&lines[..(n * CHUNK).min(lines.len())], 0..n);
        chunks
    }

    /// The chunks of the lines `lines` of a run, with the chunks `again` made again from them: the
    /// others stay as they were (D25-6).
    pub fn redo(&mut self, lines: &[(String, Mark)], again: Range<usize>) {
        let n = lines.len().div_ceil(CHUNK);
        self.hashes.resize(n, 0);
        self.lines.resize(n, Arc::default());
        for c in again.start.min(n)..again.end.min(n) {
            // One copy of the lines, which the hash reads and the `Arc` keeps (D26-16).
            let (text, hash) = chunk_text(&lines[c * CHUNK..((c + 1) * CHUNK).min(lines.len())]);
            self.hashes[c] = hash;
            self.lines[c] = Arc::new(text);
        }
    }

    /// The hash of each chunk.
    pub fn hashes(&self) -> &[u64] {
        &self.hashes
    }

    /// The text of the line `i` of the run; none past the chunks.
    pub fn line(&self, i: usize) -> Option<&str> {
        self.lines
            .get(i / CHUNK)?
            .split_terminator('\n')
            .nth(i % CHUNK)
    }
}
