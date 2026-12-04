//! The highlight of an ask, away from the loop of the UI (ASYNC-4): the runtime goes through the
//! chunks of the run that the cache has, from checkpoint to checkpoint, and parses the chunks that
//! it does not have, from the nearest checkpoint before them (DOC-3, TICKET-9).
use super::*;
use crate::text::highlight;
use std::sync::{Mutex, PoisonError};

/// What a fill of the cache did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Filled {
    /// Nothing new: the cache had each chunk, or the language is off or unknown.
    Nothing,
    /// New chunks are in the cache: the view can draw them.
    New,
    /// The chunk `at` of the run is in no checkpoint, and the ask has not its lines: the ask comes
    /// again with the lines from it, for the run whose first chunks have the hash `prefix`.
    Lines { prefix: u64, at: usize },
}

/// The chunks of the ask `ask` that `decor` does not have, made and put into it.
pub fn fill(decor: &Mutex<Decor>, ask: &Ask) -> Filled {
    let lock = || decor.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(first) = highlight::start(&ask.lang, ask.every) else {
        lock().off.insert((ask.lang.clone(), ask.every));
        return Filled::Nothing;
    };
    let (mut at, mut carry, mut new) = (start(&ask.lang, ask.every), Some(first), false);
    // The last checkpoint that the walk went through: its state is taken only for a parse.
    let mut last: Option<Arc<Chunk>> = None;
    for (c, hash) in ask.hashes.iter().enumerate() {
        let key = key(&ask.lang, ask.every, at, *hash);
        let found = lock().chunks.get(&key).cloned();
        if let Some(chunk) = found {
            if c >= ask.want {
                lock().keep_last(ask, c, Arc::clone(&chunk));
            }
            if chunk.carry.is_none() {
                break;
            }
            (at, carry, last) = (chunk.end, None, Some(chunk));
            continue;
        }
        let Some(lines) = lines_of(ask, c) else { return Filled::Lines { prefix: prefix(&ask.lang, ask.every, &ask.hashes[..c]), at: c } };
        let chunk = parse(carry.take().or_else(|| last.as_ref().and_then(|l| l.carry.clone())), lines);
        (at, carry, new) = (chunk.end, chunk.carry.clone(), true);
        let mut decor = lock();
        let chunk = decor.put(key, chunk);
        decor.keep_last(ask, c, chunk);
        drop(decor);
        if carry.is_none() {
            break;
        }
    }
    if new { Filled::New } else { Filled::Nothing }
}

/// The lines of the chunk `c` of the run, when the ask has them.
fn lines_of(ask: &Ask, c: usize) -> Option<&[String]> {
    let k = c.checked_sub(ask.from)?;
    ask.lines.get(k * CHUNK..((k + 1) * CHUNK).min(ask.lines.len())).filter(|lines| !lines.is_empty())
}

/// The chunk of `lines` from the state `carry` of the highlight; with no lines and no checkpoint
/// when the parse fails.
fn parse(carry: Option<Carry>, lines: &[String]) -> Chunk {
    match carry.and_then(|carry| carry.pieces(lines)) {
        Some((rows, next)) => {
            // The text of the state names each of its parts: equal states have equal texts.
            let end = crate::core::ui::stamp(format!("{next:?}"));
            let lines = rows.iter().map(|row| row.iter().map(|(kind, text)| (text.chars().count(), *kind)).collect()).collect();
            Chunk { end, lines, carry: Some(next) }
        }
        None => Chunk { end: 0, lines: Vec::new(), carry: None },
    }
}
