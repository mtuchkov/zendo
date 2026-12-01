//! The cache of the view: a finished result under the hash of its input (VIEW-6). Markdown, the
//! highlight of code and the rows of a document are heavy, and `update` and the view both need
//! them for the same model (LAYOUT-2): the second one takes the result of the first. The cache
//! is no state of the application: the same input gives the same result with it and without it.
use std::any::Any;
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

/// The results that one generation holds; an older generation goes when the new one is full.
const GENERATION: usize = 2048;

/// The weight of the inputs of one generation, in bytes: a rendered result is many times larger
/// than its text, so a generation of large documents ends after a few of them.
const WEIGHT: usize = 256 * 1024;

type Entry = (Rc<dyn Any>, usize);

#[derive(Default)]
struct Memo {
    new: HashMap<(&'static str, u64), Entry>,
    old: HashMap<(&'static str, u64), Entry>,
    /// The weight of the new generation.
    weight: usize,
}

impl Memo {
    /// Keep `entry` in the new generation; a full generation becomes the old one first.
    fn keep(&mut self, key: (&'static str, u64), entry: Entry) {
        let full = self.new.len() >= GENERATION || self.weight + entry.1 > WEIGHT;
        if full && !self.new.is_empty() {
            self.old = std::mem::take(&mut self.new);
            self.weight = 0;
        }
        self.weight += entry.1;
        self.new.insert(key, entry);
    }
}

thread_local! {
    static MEMO: RefCell<Memo> = RefCell::new(Memo::default());
}

/// The result of `make` for the input with the hash `stamp` and the size `weight` in bytes;
/// `kind` names the function, so two functions with the same input do not share a result. The
/// cache holds a bounded weight (VIEW-6).
pub(crate) fn memo<V: 'static>(kind: &'static str, stamp: u64, weight: usize, make: impl FnOnce() -> V) -> Rc<V> {
    let key = (kind, stamp);
    let found = MEMO.with_borrow_mut(|memo| {
        if let Some((hit, _)) = memo.new.get(&key) {
            return Some(Rc::clone(hit));
        }
        let (hit, weight) = memo.old.remove(&key)?;
        memo.keep(key, (Rc::clone(&hit), weight));
        Some(hit)
    });
    if let Some(value) = found.and_then(|hit| hit.downcast::<V>().ok()) {
        return value;
    }
    // `make` can ask the cache itself: it runs outside the borrow.
    let value = Rc::new(make());
    MEMO.with_borrow_mut(|memo| memo.keep(key, (Rc::clone(&value) as Rc<dyn Any>, weight.max(1))));
    value
}

/// The hash of an input of the cache.
pub(crate) fn stamp(input: impl Hash) -> u64 {
    let mut hasher = Fast::default();
    input.hash(&mut hasher);
    hasher.finish()
}

/// A hasher that takes eight bytes in a step: the input is the text of a document, and the
/// hash runs after each message.
#[derive(Default)]
struct Fast(u64);

const MIX: u64 = 0x9E37_79B9_7F4A_7C15;

impl Fast {
    fn word(&mut self, word: u64) {
        self.0 = (self.0.rotate_left(23) ^ word).wrapping_mul(MIX);
    }
}

impl Hasher for Fast {
    fn write(&mut self, bytes: &[u8]) {
        let (words, rest) = bytes.as_chunks::<8>();
        words.iter().for_each(|word| self.word(u64::from_le_bytes(*word)));
        let rest = rest.iter().fold(bytes.len() as u64, |word, byte| (word << 8) | u64::from(*byte));
        self.word(rest);
    }

    fn write_u64(&mut self, n: u64) {
        self.word(n);
    }

    fn write_usize(&mut self, n: usize) {
        self.word(n as u64);
    }

    fn finish(&self) -> u64 {
        let mixed = self.0 ^ (self.0 >> 29);
        mixed.wrapping_mul(MIX) ^ (mixed >> 32)
    }
}

#[cfg(test)]
#[path = "memo_tests.rs"]
mod tests;
