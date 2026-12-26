//! The highlight of an ask, away from the loop of the UI (ASYNC-4): the runtime goes through the
//! chain of the chunks of the run that the cache has, and parses the chunks that it does not have,
//! or whose kinds it dropped, from the nearest checkpoint before them (DOC-3, TICKET-9). Before
//! each parse it asks whether a window still wants the run, and stops when none does (TICKET-10).
use super::{Arc, Ask, Carry, ChunkKinds, Decor, key, start_in, weight};
use crate::text::highlight;
use crate::text::memo;
use std::sync::{Mutex, MutexGuard};

/// What a fill of the cache did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Filled {
    /// Nothing new: the cache had each chunk, or the language is off or unknown, or no window
    /// wants the run any more.
    Nothing,
    /// New chunks are in the cache: the view can draw them.
    New,
}

/// The place where a parse can go on from: the chunk `c` and the hash of the state at its start,
/// and the key of the chunk before it, whose checkpoint has that state (none: the start of the run).
#[derive(Clone, Copy)]
struct Base {
    c: usize,
    at: u64,
    checkpoint: Option<u64>,
}

/// The chunks of the ask `ask` that `decor` does not have, made and put into it.
pub fn fill(decor: &Mutex<Decor>, ask: &Ask) -> Filled {
    fill_while(decor, ask, &mut || true)
}

/// `fill` while `wanted` says, before each parse, that a window wants the run (TICKET-10).
pub(super) fn fill_while(
    decor: &Mutex<Decor>,
    ask: &Ask,
    wanted: &mut dyn FnMut() -> bool,
) -> Filled {
    let lock = || decor.lock().unwrap();
    // The run is of one load of the syntaxes: the one that `start_in` saw (SYNTAX-5).
    let (generation, first) = highlight::start_in(&ask.lang, ask.every);
    if !lock().adopt(generation) {
        return Filled::Nothing;
    }
    let Some(first) = first else {
        lock().off.insert((ask.lang.clone(), ask.every, generation));
        return Filled::Nothing;
    };
    let (mut base, mut new) = (
        Base {
            c: 0,
            at: start_in(&ask.lang, ask.every, generation),
            checkpoint: None,
        },
        false,
    );
    let mut at = base.at;
    for (c, hash) in ask.hashes().iter().enumerate() {
        let key = key(&ask.lang, ask.every, at, *hash);
        let found = known(&mut lock(), ask, c, key);
        match found {
            Known::Failed => break,
            Known::Done(end) => {
                if lock().carries.contains(key) {
                    base = Base {
                        c: c + 1,
                        at: end,
                        checkpoint: Some(key),
                    };
                }
                at = end;
                continue;
            }
            Known::Missing => {}
        }
        if !wanted() {
            return if new { Filled::New } else { Filled::Nothing };
        }
        // A checkpoint that another parse dropped since: the parse goes on from the start.
        let carry = base.checkpoint.and_then(|k| lock().carries.get(k).cloned());
        if carry.is_none() {
            base = Base {
                c: 0,
                at: start_in(&ask.lang, ask.every, generation),
                checkpoint: None,
            };
        }
        match parse_from(
            decor,
            ask,
            base,
            (c, carry.unwrap_or_else(|| first.clone())),
        ) {
            Some(next) => (base, at, new) = (next, next.at, true),
            None => return Filled::New,
        }
    }
    if new { Filled::New } else { Filled::Nothing }
}

/// What the cache knows of a chunk.
enum Known {
    /// Its end, and the kinds if the ask shows it.
    Done(u64),
    Failed,
    Missing,
}

/// What `decor` knows of the chunk `c` of the ask under `key`; a chunk that the ask shows is known
/// with its kinds only, and is its last one of its place.
fn known(decor: &mut MutexGuard<Decor>, ask: &Ask, c: usize, key: u64) -> Known {
    match decor.ends.get(key).copied() {
        None => Known::Missing,
        Some(None) => Known::Failed,
        Some(Some(end)) if c < ask.want => Known::Done(end),
        Some(Some(end)) => match decor.kinds.get(key).cloned() {
            Some(kinds) => {
                decor.keep_last(ask, c, kinds);
                Known::Done(end)
            }
            None => Known::Missing,
        },
    }
}

/// Parse the chunks from `base` to `c` of the ask from the state `carry` at `base`, into `decor`:
/// the place after `c`; none when a parse failed. The lines of each chunk and the hash under which
/// its kinds go are of the same text, the one of the ask.
fn parse_from(
    decor: &Mutex<Decor>,
    ask: &Ask,
    base: Base,
    (c, carry): (usize, Carry),
) -> Option<Base> {
    let (mut at, mut carry) = (base.at, Some(carry));
    for p in base.c..=c {
        let key = key(&ask.lang, ask.every, at, ask.hashes()[p]);
        let generation = carry.as_ref().map(Carry::generation);
        let Some((kinds, next)) = carry.take().and_then(|carry| carry.pieces(ask.lines(p))) else {
            // A state of a load that a reload replaced is no failure of the text: the next fill
            // parses it with the new syntaxes (SYNTAX-5).
            let mut d = decor.lock().unwrap();
            if generation == Some(d.generation) && generation == Some(highlight::generation()) {
                d.ends.put(key, None, 1);
            }
            return None;
        };
        // The text of the state names each of its parts: equal states have equal texts.
        let end = memo::stamp(format!("{next:?}"));
        let kinds: ChunkKinds = Arc::new(
            kinds
                .iter()
                .map(|row| {
                    row.iter()
                        .map(|(kind, text)| (text.chars().count(), *kind))
                        .collect()
                })
                .collect(),
        );
        let mut d = decor.lock().unwrap();
        d.ends.put(key, Some(end), 1);
        d.carries.put(key, next.clone(), 1);
        d.kinds.put(key, Arc::clone(&kinds), weight(&kinds));
        if p >= ask.want {
            d.keep_last(ask, p, kinds);
        }
        (at, carry) = (end, Some(next));
        if p == c {
            return Some(Base {
                c: c + 1,
                at,
                checkpoint: Some(key),
            });
        }
    }
    None
}
