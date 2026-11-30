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

#[derive(Default)]
struct Memo {
    new: HashMap<(&'static str, u64), Rc<dyn Any>>,
    old: HashMap<(&'static str, u64), Rc<dyn Any>>,
}

thread_local! {
    static MEMO: RefCell<Memo> = RefCell::new(Memo::default());
}

/// The result of `make` for the input with the hash `stamp`; `kind` names the function, so two
/// functions with the same input do not share a result.
pub(crate) fn memo<V: 'static>(kind: &'static str, stamp: u64, make: impl FnOnce() -> V) -> Rc<V> {
    let key = (kind, stamp);
    let found = MEMO.with_borrow_mut(|memo| {
        let hit = memo.new.get(&key).cloned().or_else(|| memo.old.remove(&key));
        if let Some(hit) = &hit {
            memo.new.insert(key, Rc::clone(hit));
        }
        hit
    });
    if let Some(value) = found.and_then(|hit| hit.downcast::<V>().ok()) {
        return value;
    }
    // `make` can ask the cache itself: it runs outside the borrow.
    let value = Rc::new(make());
    MEMO.with_borrow_mut(|memo| {
        if memo.new.len() >= GENERATION {
            memo.old = std::mem::take(&mut memo.new);
        }
        memo.new.insert(key, Rc::clone(&value) as Rc<dyn Any>);
    });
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
