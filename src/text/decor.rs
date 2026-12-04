//! The decoration of documents (DOC-3, DOC-6, TICKET-9): the kinds of the code of a document,
//! which the view takes from its cache and the runtime makes away from the loop of the UI
//! (ASYNC-4). A result is in the cache under the hash of its input, with no ticket: the language,
//! the state of the highlight at the start of a chunk of lines, and the lines of the chunk. The
//! state at the end of each chunk is a checkpoint: an ask goes on from the nearest one, so a jump
//! into a long file parses from there. The geometry of the rows needs none of it (DOC-3). The
//! last kinds of each chunk of a place stay too: while the new kinds of an edited chunk are on
//! their way, the view shows the old ones on the lines as they are now (VIEW-7); a chunk that never
//! had kinds shows plain (DOC-6). The diffs of the delta pane are in it too (`decor_delta.rs`).
use crate::text::highlight::{Carry, Kind};
use crate::text::markdown::{Kept, Mark};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::sync::Arc;

#[path = "decor_fill.rs"]
mod fill;
#[path = "decor_paint.rs"]
mod paint;
#[path = "decor_delta.rs"]
mod delta;
pub use delta::{Diff, DiffAsk};
pub use fill::{Filled, fill};
pub use paint::{BlockRows, Lit};

/// The lines of a chunk: the cache keeps a checkpoint of the highlight every `CHUNK` lines.
pub const CHUNK: usize = 64;

/// The chunks that the cache holds at most: then it starts again (VIEW-6, DOC-26).
const LIMIT: usize = 4096;

/// A run of code of a document: the lines of a code file, or the body of a fence. `first` is its
/// first source line, `len` its lines, and `want` the lines of the run that a window shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Run {
    pub lang: String,
    /// A code file, where every language is on, or a fence of `FILE_FENCE`.
    pub every: bool,
    pub first: usize,
    pub len: usize,
    pub want: Range<usize>,
}

/// The kinds of the chars of a line, in runs: the number of chars and their kind.
pub type Kinds = Vec<(usize, Kind)>;

/// The highlight of one chunk: the kinds of its lines, and the state of the highlight at its end
/// as a hash and as a checkpoint. A chunk whose parse failed has no lines and no checkpoint: the
/// chunks after it have no colors.
#[derive(Debug)]
pub struct Chunk {
    end: u64,
    lines: Vec<Kinds>,
    carry: Option<Carry>,
}

/// An ask for the highlight of a run, which `update` gives the runtime (DOC-3, ASYNC-4): the hash
/// of the lines of each chunk of the run up to the last one that a window shows, the first one
/// that it shows, and the lines of the chunks from `from` on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    pub lang: String,
    pub every: bool,
    /// The first source line of the run in its document: the place of its chunks.
    pub first: usize,
    pub hashes: Vec<u64>,
    pub want: usize,
    pub from: usize,
    pub lines: Vec<String>,
}

/// The cache of the view for the highlight of code. The runtime holds it and fills it; the view
/// reads it (VIEW-4 to VIEW-7). The languages that are off or unknown are kept too, and the asks
/// that run.
#[derive(Debug, Default)]
pub struct Decor {
    chunks: BTreeMap<u64, Arc<Chunk>>,
    /// The last chunk of each place: the language, the first line of the run and the chunk.
    last: BTreeMap<Place, Arc<Chunk>>,
    off: BTreeSet<(String, bool)>,
    running: BTreeSet<u64>,
    /// The last diffs of the delta pane, the newest last, under the keys of their inputs.
    diffs: std::collections::VecDeque<(u64, Arc<Diff>)>,
}

/// The place of a chunk: the language of its run, the first source line of the run, and its
/// number in the run.
type Place = (String, bool, usize, usize);

/// The cache with nothing in it: `update` and a test draw with it.
static NONE: Decor = Decor { chunks: BTreeMap::new(), last: BTreeMap::new(), off: BTreeSet::new(), running: BTreeSet::new(), diffs: std::collections::VecDeque::new() };

/// The hash of the state of the highlight at the start of a run in `lang`.
fn start(lang: &str, every: bool) -> u64 {
    crate::core::ui::stamp((lang, every, "start"))
}

/// The key of a chunk of a run in `lang` whose state at its start has the hash `at`, and whose
/// lines have the hash `lines`.
fn key(lang: &str, every: bool, at: u64, lines: u64) -> u64 {
    crate::core::ui::stamp((lang, every, at, lines))
}

impl Decor {
    /// The cache with nothing in it.
    pub fn none() -> &'static Decor {
        &NONE
    }

    /// Whether the cache has no highlight: the view has nothing to put on the rows.
    pub fn is_empty(&self) -> bool {
        self.chunks.is_empty()
    }

    /// The chunks of a run in `lang` with the hashes `hashes` of its chunks that the cache has,
    /// from the first one up to the first one that it does not have (DOC-6).
    pub fn chunks(&self, lang: &str, every: bool, hashes: &[u64]) -> Vec<&Chunk> {
        let mut at = start(lang, every);
        hashes
            .iter()
            .map_while(|h| {
                let chunk = self.chunks.get(&key(lang, every, at, *h))?;
                at = chunk.end;
                Some(&**chunk)
            })
            .collect()
    }

    /// Whether the ask needs no work: its language is off, or the cache has each chunk that it
    /// asks for, or the same ask runs already. Else it runs from now on.
    pub fn begin(&mut self, ask: &Ask) -> bool {
        let done = self.off.contains(&(ask.lang.clone(), ask.every)) || self.chunks(&ask.lang, ask.every, &ask.hashes).len() == ask.hashes.len();
        !done && self.running.insert(ask_key(ask))
    }

    /// The ask ran.
    pub fn end(&mut self, ask: &Ask) {
        self.running.remove(&ask_key(ask));
    }

    /// The last kinds of the chunk `c` of the run in `lang` that starts at the source line
    /// `first`: what the view shows until the new kinds come (VIEW-7).
    pub fn last(&self, lang: &str, every: bool, first: usize, c: usize) -> Option<&Chunk> {
        self.last.get(&(lang.to_string(), every, first, c)).map(|c| &**c)
    }

    fn put(&mut self, key: u64, chunk: Chunk) -> Arc<Chunk> {
        if self.chunks.len() >= LIMIT {
            self.chunks.clear();
        }
        let chunk = Arc::new(chunk);
        self.chunks.insert(key, Arc::clone(&chunk));
        chunk
    }

    /// The chunk `chunk` is the last one of its place.
    fn keep_last(&mut self, ask: &Ask, c: usize, chunk: Arc<Chunk>) {
        if self.last.len() >= LIMIT {
            self.last.clear();
        }
        self.last.insert((ask.lang.clone(), ask.every, ask.first, c), chunk);
    }
}

/// The identity of an ask: two asks of the same lines do the same work.
fn ask_key(ask: &Ask) -> u64 {
    crate::core::ui::stamp((&ask.lang, ask.every, &ask.hashes, ask.want))
}

/// The hash of the lines of each chunk of the lines `lines` of a run, up to the chunk of the line
/// `upto` (TICKET-9).
pub fn hashes(lines: &[(String, Mark)], upto: usize) -> Vec<u64> {
    let n = upto.min(lines.len().saturating_sub(1)) / CHUNK + 1;
    lines.chunks(CHUNK).take(n).map(|chunk| crate::core::ui::stamp(chunk.iter().map(|(l, _)| l.as_str()).collect::<Vec<_>>())).collect()
}

/// The ask for the lines `run.want` of the run `run` of the document `kept`, with the lines from
/// the chunk `from` on, else from the first chunk that it wants (DOC-3).
pub fn ask(kept: &Kept, run: &Run, from: Option<usize>) -> Ask {
    let lines = &kept.source()[run.first..run.first + run.len];
    let hashes = hashes(lines, run.want.end.saturating_sub(1));
    let want = (run.want.start / CHUNK).min(hashes.len() - 1);
    let from = from.unwrap_or(want).min(want);
    let end = (hashes.len() * CHUNK).min(lines.len());
    let lines = lines[from * CHUNK..end].iter().map(|(l, _)| l.clone()).collect();
    Ask { lang: run.lang.clone(), every: run.every, first: run.first, hashes, want, from, lines }
}

/// The asks for the runs of code of the rows `rows` of the document `kept`. With `from`, the
/// runtime asked for the lines of the run whose first chunks have that hash from that chunk on:
/// only that run is asked for again, with them.
pub fn asks(kept: &Kept, rows: Range<usize>, from: Option<(u64, usize)>) -> Vec<Ask> {
    let runs = kept.code_runs(rows);
    match from {
        None => runs.iter().map(|run| ask(kept, run, None)).collect(),
        Some((prefix, at)) => runs.iter().filter(|run| prefix_of(kept, run, at) == Some(prefix)).map(|run| ask(kept, run, Some(at))).collect(),
    }
}

/// The hash of the language and of the hashes of the first `n` chunks of the run `run`.
fn prefix_of(kept: &Kept, run: &Run, n: usize) -> Option<u64> {
    let lines = &kept.source()[run.first..run.first + run.len];
    let hashes = if n == 0 { Vec::new() } else { hashes(lines, n * CHUNK - 1) };
    (hashes.len() >= n).then(|| prefix(&run.lang, run.every, &hashes[..n]))
}

/// The hash of a language and of the hashes of the first chunks of a run.
pub fn prefix(lang: &str, every: bool, hashes: &[u64]) -> u64 {
    crate::core::ui::stamp((lang, every, hashes))
}

/// The cache with the highlight of each run of code of `kept`, as the runtime makes it: a test
/// compares the rows with the ones of a whole render.
#[cfg(test)]
pub(crate) fn filled(kept: &Kept) -> Decor {
    let decor = std::sync::Mutex::new(Decor::default());
    for run in kept.code_runs(0..kept.totals().0) {
        let _ = fill(&decor, &ask(kept, &run, Some(0)));
    }
    decor.into_inner().unwrap_or_default()
}

/// The rows of the blocks of `kept` before the first block that is not current, with the
/// highlight of `decor`, as the views draw them (DOC-3).
#[cfg(test)]
pub(crate) fn painted(kept: &Kept, decor: &Decor) -> Vec<crate::text::ink::Row> {
    let lit = Lit::of(kept, decor, 0..kept.totals().0);
    let current = (0..kept.block_count()).map_while(|i| kept.view(i).filter(|v| v.state == crate::text::markdown::BlockState::Current));
    current.flat_map(|v| lit.rows((v.text, v.starts, v.code), 0..v.rows, (v.line, v.src))).collect()
}

#[cfg(test)]
#[path = "decor_tests.rs"]
mod tests;
