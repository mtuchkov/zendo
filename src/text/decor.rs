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
use store::Lru;

#[path = "decor_fill.rs"]
mod fill;
#[path = "decor_paint.rs"]
mod paint;
#[path = "decor_delta.rs"]
mod delta;
#[path = "decor_store.rs"]
mod store;
#[path = "decor_run.rs"]
mod run;
pub use delta::{DeltaText, Diff, DiffAsk};
pub use fill::{Filled, fill};
pub use paint::{BlockRows, Lit};
pub use run::{Highlight, Running, run};

/// The lines of a chunk: the cache keeps a checkpoint of the highlight every `CHUNK` lines.
pub const CHUNK: usize = 64;

/// The chunks whose end the cache keeps at most: the chain of the states of the highlight through
/// a run, 16 bytes each (DOC-26).
const ENDS: usize = 1 << 20;

/// The checkpoints that the cache keeps at most: the states of the highlight, about a kilobyte
/// each.
const CARRIES: usize = 1 << 14;

/// The bytes of kinds that the cache keeps at most, by an estimate (VIEW-6, DOC-26).
const KINDS: usize = 32 << 20;

/// The bytes of the last kinds of lines that the cache keeps at most, by an estimate.
const LAST: usize = 8 << 20;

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

/// The kinds of the lines of a chunk.
pub type ChunkKinds = Arc<Vec<Kinds>>;

/// An ask for the highlight of a run, which `update` gives the runtime (DOC-3, ASYNC-4): the hash
/// of the lines of each chunk of the run up to the last one that a window shows, the first one
/// that it shows, and the lines of the chunks from `from` on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ask {
    pub lang: String,
    pub every: bool,
    /// The identity of the document of the run: the last kinds of a line are of its document.
    pub doc: u64,
    pub hashes: Vec<u64>,
    pub want: usize,
    pub from: usize,
    pub lines: Vec<String>,
}

/// The cache of the view for the highlight of code. The runtime holds it and fills it; the view
/// reads it (VIEW-4 to VIEW-7). Under the key of each chunk it keeps the hash of the state at its
/// end (the chain of a run), the state itself (a checkpoint) and the kinds of its lines, each in a
/// store of its own bound, so that dropped kinds cost the parse of their chunk only. It keeps the
/// languages that are off or unknown, and the parses that run (TICKET-10).
#[derive(Debug)]
pub struct Decor {
    /// The hash of the state at the end of each chunk; none when its parse failed.
    ends: Lru<Option<u64>>,
    carries: Lru<Carry>,
    kinds: Lru<ChunkKinds>,
    /// The last kinds of each line under its language, its document and its text.
    last: Lru<Kinds>,
    off: BTreeSet<(String, bool)>,
    /// The parse that runs for each run, and the number of the last frame that asked.
    runs: BTreeMap<u64, run::Runner>,
    frame: u64,
    /// The last diffs of the delta pane, the newest last, under the keys of their inputs.
    diffs: std::collections::VecDeque<(u64, Arc<Diff>)>,
}

/// The cache with nothing in it: `update` and a test draw with it.
static NONE: Decor = Decor::empty();

impl Default for Decor {
    fn default() -> Self {
        Decor::empty()
    }
}

/// The hash of the state of the highlight at the start of a run in `lang`.
fn start(lang: &str, every: bool) -> u64 {
    crate::core::ui::stamp((lang, every, "start"))
}

/// The key of a chunk of a run in `lang` whose state at its start has the hash `at`, and whose
/// lines have the hash `lines`.
fn key(lang: &str, every: bool, at: u64, lines: u64) -> u64 {
    crate::core::ui::stamp((lang, every, at, lines))
}

/// The weight of the kinds of a chunk in bytes, by an estimate.
fn weight(lines: &[Kinds]) -> usize {
    lines.iter().map(|l| 24 + 16 * l.len()).sum::<usize>() + 64
}

impl Decor {
    const fn empty() -> Decor {
        Decor { ends: Lru::new(ENDS), carries: Lru::new(CARRIES), kinds: Lru::new(KINDS), last: Lru::new(LAST), off: BTreeSet::new(), runs: BTreeMap::new(), frame: 0, diffs: std::collections::VecDeque::new() }
    }

    /// The cache with the bounds `ends`, `carries` and `kinds` (in bytes): a test of the bounds.
    #[cfg(test)]
    pub(crate) fn bounded(ends: usize, carries: usize, kinds: usize) -> Decor {
        Decor { ends: Lru::new(ends), carries: Lru::new(carries), kinds: Lru::new(kinds), ..Decor::empty() }
    }

    /// The cache with nothing in it.
    pub fn none() -> &'static Decor {
        &NONE
    }

    /// Whether the cache has no highlight: the view has nothing to put on the rows.
    pub fn is_empty(&self) -> bool {
        self.ends.is_empty()
    }

    /// Whether the language is off or unknown: no color comes for it.
    pub fn off(&self, lang: &str, every: bool) -> bool {
        self.off.contains(&(lang.to_string(), every))
    }

    /// The kinds of the chunks of a run in `lang` with the hashes `hashes` of its chunks, along the
    /// chain of the states that the cache has, up to the first chunk that it has not: none for a
    /// chunk whose kinds it dropped (DOC-6).
    pub fn chunks(&self, lang: &str, every: bool, hashes: &[u64]) -> Vec<Option<&ChunkKinds>> {
        let mut out = Vec::new();
        let mut at = Some(start(lang, every));
        for h in hashes {
            let Some(key) = at.map(|at| key(lang, every, at, *h)) else { break };
            let Some(end) = self.ends.get(key) else { break };
            out.push(self.kinds.get(key));
            at = *end;
        }
        out
    }

    /// The last kinds of the line `line` of the document `doc` in `lang`: what the view shows on
    /// it until its new kinds come, also after the line moved (VIEW-7). A line that never had
    /// kinds in its document has none.
    pub fn last(&self, lang: &str, every: bool, doc: u64, line: &str) -> Option<&Kinds> {
        self.last.get(line_key(lang, every, doc, line))
    }

    /// The kinds `kinds` of the chunk `c` of the ask are the last kinds of its lines.
    fn keep_last(&mut self, ask: &Ask, c: usize, kinds: ChunkKinds) {
        let Some(k) = c.checked_sub(ask.from) else { return };
        let lines = ask.lines.iter().skip(k * CHUNK).take(CHUNK);
        for (line, kinds) in lines.zip(kinds.iter()) {
            self.last.put(line_key(&ask.lang, ask.every, ask.doc, line), kinds.clone(), 24 + 16 * kinds.len());
        }
    }

    /// Whether the cache has each chunk that the ask asks for, with the kinds of the chunks that it
    /// shows; the chain of the chunks and the kinds of the window are used now, so that the bounds
    /// keep them. The kinds of the chunks above the window are not: they go before the kinds of
    /// another window that shows (D25-9).
    fn covers(&mut self, ask: &Ask) -> bool {
        let mut at = Some(start(&ask.lang, ask.every));
        for (c, h) in ask.hashes.iter().enumerate() {
            let Some(key) = at.map(|at| key(&ask.lang, ask.every, at, *h)) else { return true };
            let Some(end) = self.ends.get(key).copied() else { return false };
            self.ends.touch(key);
            self.carries.touch(key);
            if c >= ask.want {
                self.kinds.touch(key);
            }
            if c >= ask.want && end.is_some() && !self.kinds.contains(key) {
                return false;
            }
            at = end;
        }
        true
    }
}

/// The key of the last kinds of the line `line` of the document `doc` in `lang`.
fn line_key(lang: &str, every: bool, doc: u64, line: &str) -> u64 {
    crate::core::ui::stamp((lang, every, doc, line))
}

/// The identity of the run of an ask: its language and the lines of its first chunk. One parse
/// runs for it at a time (TICKET-10).
fn run_id(ask: &Ask) -> u64 {
    crate::core::ui::stamp((&ask.lang, ask.every, ask.hashes.first()))
}

/// The hash of the lines of a chunk.
pub fn chunk_hash(lines: &[(String, Mark)]) -> u64 {
    crate::core::ui::stamp(lines.iter().map(|(l, _)| l.as_str()).collect::<Vec<_>>())
}

/// The hash of the lines of each chunk of the lines `lines` of a run, up to the chunk of the line
/// `upto` (TICKET-9).
pub fn hashes(lines: &[(String, Mark)], upto: usize) -> Vec<u64> {
    let n = upto.min(lines.len().saturating_sub(1)) / CHUNK + 1;
    lines.chunks(CHUNK).take(n).map(chunk_hash).collect()
}

/// The ask for the lines `run.want` of the run `run` of the document `kept`, with the lines from
/// the chunk `from` on, else from the first chunk that it wants (DOC-3).
pub fn ask(kept: &Kept, run: &Run, from: Option<usize>) -> Ask {
    let lines = &kept.source()[run.first..run.first + run.len];
    let hashes = kept.run_hashes(run, run.want.end.saturating_sub(1)).into_owned();
    let want = (run.want.start / CHUNK).min(hashes.len() - 1);
    let from = from.unwrap_or(want).min(want);
    let end = (hashes.len() * CHUNK).min(lines.len());
    let lines = lines[from * CHUNK..end].iter().map(|(l, _)| l.clone()).collect();
    Ask { lang: run.lang.clone(), every: run.every, doc: kept.id(), hashes, want, from, lines }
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
    let hashes = if n == 0 { std::borrow::Cow::Owned(Vec::new()) } else { kept.run_hashes(run, n * CHUNK - 1) };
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
