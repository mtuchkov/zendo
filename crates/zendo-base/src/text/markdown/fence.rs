//! A code fence that is open at the start of a block (DOC-16), the cuts of its lines into pieces
//! (DOC-15), and the cache of the highlight of its pieces (DOC-9, BUDGET-1).
use super::is_separator;
use crate::text::highlight;
use crate::text::highlight::{Carry, Rows};
use crate::text::memo;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::iter;
use std::ops::Range;
use std::sync::{Arc, Mutex, OnceLock};

/// The lines of a fence since the start of a block, at most.
pub(super) const FENCE_RUN: usize = 32;

/// The bytes that the cache of the pieces holds at most, by an estimate: then it starts again
/// (DOC-26).
pub(super) const CACHE_BYTES: usize = 32 << 20;

/// The bytes that a state of the highlight takes, by an estimate: its stack of contexts and of
/// scopes.
const STATE_BYTES: usize = 1024;

/// A code fence that is open at the start of a part of a whole render: its language, and the state
/// of its highlight there. Two fences are the same with the same language and the same state
/// (DOC-16): then the same lines render the same in both. A fence with no colors has no state, so a
/// change of its lines changes nothing after them: the fences of the blocks of the model have none
/// (DOC-3).
#[derive(Clone, Debug)]
pub struct Fence {
    lang: String,
    /// `file`: the fence of a whole file in the note pane, where every language is on.
    file: bool,
    /// None: the fence has no colors. The fences of a block, of the next block and of the cache
    /// share one state.
    carry: Option<Arc<Carry>>,
    /// The hash of the language, the flag and the whole state, made once: the stores of blocks
    /// key a block by a hash of its state.
    hash: u64,
}

impl PartialEq for Fence {
    fn eq(&self, other: &Self) -> bool {
        (&self.lang, self.file, &self.carry) == (&other.lang, other.file, &other.carry)
    }
}

impl Eq for Fence {}

impl Hash for Fence {
    fn hash<H: Hasher>(&self, h: &mut H) {
        self.hash.hash(h);
    }
}

/// The language of the fence that the line `head` opens, and whether it is the fence of a whole
/// file (`FILE_FENCE`), where every language is on.
pub(crate) fn fence_info(head: &str) -> (String, bool) {
    let mut info = head.trim_start().trim_start_matches('`').split_whitespace();
    let lang = info.next().unwrap_or("").to_string();
    (lang, info.next() == Some(super::FILE_FENCE))
}

/// Whether the line `text` opens or closes a code fence: it starts with three backticks after its
/// indent, as the renders of notes read it.
pub(super) fn is_fence(text: &str) -> bool {
    text.trim_start().starts_with("```")
}

/// The pieces of some lines from a fence, and the fence after them.
type Piece = (Fence, Rows, Fence);
type Cache = HashMap<(u64, u64), Piece>;
static CACHE: OnceLock<Mutex<(Cache, usize)>> = OnceLock::new();

impl Fence {
    fn new(lang: String, file: bool, carry: Option<Carry>) -> Fence {
        // The text of the state names each of its parts: equal states have equal texts.
        // The state names its load of the syntaxes too: after a reload, no key finds the old pieces
        // (SYNTAX-5).
        let hash = memo::stamp((&lang, file, carry.as_ref().map(|c| format!("{c:?}"))));
        Fence {
            lang,
            file,
            carry: carry.map(Arc::new),
            hash,
        }
    }

    /// The fence that the line `head` opens, before its first line of code.
    pub(super) fn opened(head: &str) -> Fence {
        let (lang, file) = fence_info(head);
        let carry = if lang.is_empty() {
            None
        } else {
            highlight::start(&lang, file)
        };
        Fence::new(lang, file, carry)
    }

    /// The pieces of the lines `body` of this fence, and the fence after them: piece by piece, as
    /// the blocks of the fence cut them, so that a render of the whole note finds the pieces that
    /// its blocks put into the cache. A piece whose parse fails has no colors, nor the pieces after
    /// it, as in the blocks.
    pub(super) fn go_on(&self, body: &[String]) -> (Option<Rows>, Fence) {
        self.carry.as_ref().map_or_else(
            || (None, self.clone()),
            |_| {
                let mut out = Rows::new();
                let mut fence = self.clone();
                for range in pieces(body) {
                    let (rows, next) = fence.piece(&body[range]);
                    fence = next;
                    let Some(rows) = rows else { break };
                    out.extend(rows);
                }
                (Some(out), fence)
            },
        )
    }

    /// A fence with no colors: the state of a fence for the words, which code has none of.
    pub(super) fn plain() -> Fence {
        Fence::new(String::new(), false, None)
    }

    /// The pieces of the lines `body` of one block of this fence, and the fence after them: from
    /// the cache when the same lines came from the same state before.
    fn piece(&self, body: &[String]) -> (Option<Rows>, Fence) {
        let Some(carry) = &self.carry else {
            return (None, self.clone());
        };
        let key = (self.hash, memo::stamp(body));
        let cache = CACHE.get_or_init(|| Mutex::new((HashMap::new(), 0)));
        let hit = cache
            .lock()
            .unwrap()
            .0
            .get(&key)
            .filter(|(at, ..)| at == self)
            .map(|(_, rows, next)| (rows.clone(), next.clone()));
        if let Some((rows, next)) = hit {
            return (Some(rows), next);
        }
        let Some((rows, carry)) = carry.pieces(body) else {
            return (None, Fence::new(self.lang.clone(), self.file, None));
        };
        let next = Fence::new(self.lang.clone(), self.file, Some(carry));
        put(
            &mut cache.lock().unwrap(),
            key,
            (self.clone(), rows.clone(), next.clone()),
        );
        (Some(rows), next)
    }
}

/// The piece `piece` under `key` in the cache `c`, with the bytes that it holds: the cache starts
/// again when it would hold more than its limit (DOC-26).
fn put(c: &mut (Cache, usize), key: (u64, u64), piece: Piece) {
    let weight = STATE_BYTES
        + piece
            .1
            .iter()
            .flatten()
            .map(|(_, text)| text.len() + 32)
            .sum::<usize>();
    if c.1 + weight > CACHE_BYTES {
        *c = (HashMap::new(), 0);
    }
    c.1 += weight;
    c.0.insert(key, piece);
}

/// The ranges of the lines of the body of a fence that the blocks of the fence hold.
fn pieces(body: &[String]) -> Vec<Range<usize>> {
    let mut cuts = Cuts::default();
    let starts: Vec<usize> = (0..body.len()).filter(|&i| cuts.cut(&body[i])).collect();
    let ends = starts.iter().copied().chain([body.len()]);
    iter::once(0)
        .chain(starts.iter().copied())
        .zip(ends)
        .map(|(a, b)| a..b)
        .collect()
}

/// Where a block starts in the lines of a code fence (DOC-15): after a blank line, and after at
/// most 32 lines, but not between two rows of a table, whose widths come from all its rows. A table
/// is a run of bar lines from the row over a separator row, as a table reads it (D15-4).
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Cuts {
    /// The lines since the start of the block.
    len: usize,
    blank: bool,
    bar: bool,
    table: bool,
}

impl Cuts {
    /// Whether a block starts at `line`, the next line of the fence, which this takes in.
    pub(super) fn cut(&mut self, line: &str) -> bool {
        let blank = line.trim().is_empty();
        let bar = line.trim_start().starts_with('|');
        let table = self.bar && bar && (self.table || is_separator(line));
        let cut = (self.blank && !blank) || (self.len >= FENCE_RUN && !table);
        *self = Cuts {
            len: if cut { 1 } else { self.len + 1 },
            blank,
            bar,
            table,
        };
        cut
    }
}

#[cfg(test)]
#[path = "fence_tests.rs"]
mod tests;
