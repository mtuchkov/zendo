//! The cache of the view: a finished result under the hash of its input (VIEW-6). Markdown, the
//! highlight of code and the rows of a document are heavy, and `update` and the view both need
//! them for the same model (LAYOUT-2): the second one takes the result of the first. The cache
//! is no state of the application: the same input gives the same result with it and without it.
use crate::docs::notes;
use std::any::Any;
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::hash::{Hash, Hasher};
use std::rc::Rc;
use std::{cell, mem};

/// The results that one generation holds; an older generation goes when the new one is full.
const GENERATION: usize = 2048;

/// The weight of the inputs of one generation, in bytes: a rendered result is many times larger
/// than its text, so a generation of large documents ends after a few of them.
const WEIGHT: usize = 256 * 1024;

/// A result of an input of more than this weight is heavy: it does not go into the
/// generations, so a large document does not push the small results out in each frame.
const HEAVY: usize = WEIGHT / 4;

/// The heavy results that the cache keeps: the document, its delta, and the ones before them.
const HEAVY_KEPT: usize = 4;

type Key = (&'static str, u64);
type Entry = (Rc<dyn Any>, usize);

#[derive(Default)]
struct Memo {
    new: HashMap<Key, Entry>,
    old: HashMap<Key, Entry>,
    /// The weight of the new generation.
    weight: usize,
    /// The last heavy results, the newest last.
    heavy: VecDeque<(Key, Rc<dyn Any>)>,
}

impl Memo {
    /// The result of `key`, if the cache has it; a result of the old generation comes back into
    /// the new one, and a heavy result becomes the newest.
    fn find(&mut self, key: Key) -> Option<Rc<dyn Any>> {
        if let Some(at) = self.heavy.iter().position(|(held, _)| *held == key) {
            let entry = self.heavy.remove(at)?;
            self.heavy.push_back((key, Rc::clone(&entry.1)));
            return Some(entry.1);
        }
        if let Some((hit, _)) = self.new.get(&key) {
            return Some(Rc::clone(hit));
        }
        let (hit, weight) = self.old.remove(&key)?;
        self.keep(key, (Rc::clone(&hit), weight));
        Some(hit)
    }

    /// Keep `entry`: a heavy one beside the generations, the others in the new generation; a
    /// full generation becomes the old one first.
    fn keep(&mut self, key: Key, entry: Entry) {
        if entry.1 > HEAVY {
            if self.heavy.len() >= HEAVY_KEPT {
                self.heavy.pop_front();
            }
            return self.heavy.push_back((key, entry.0));
        }
        let full = self.new.len() >= GENERATION || self.weight + entry.1 > WEIGHT;
        if full && !self.new.is_empty() {
            self.old = mem::take(&mut self.new);
            self.weight = 0;
        }
        self.weight += entry.1;
        self.new.insert(key, entry);
    }
}

thread_local! {
    static MEMO: RefCell<Memo> = RefCell::new(Memo::default());
    /// The asks of each kind on this thread: a test counts the work of a message.
    static ASKED: RefCell<HashMap<&'static str, usize>> = RefCell::default();
    /// The results of each kind that the cache made on this thread, not found.
    static MADE: RefCell<HashMap<&'static str, usize>> = RefCell::default();
}

/// The results of `kind` that the cache made on this thread, not found: a test counts the renders
/// of a message.
pub fn made(kind: &'static str) -> usize {
    MADE.with_borrow(|made| made.get(kind).copied().unwrap_or(0))
}

/// The times that the cache was asked for a result of `kind` on this thread, found or made.
pub fn asked(kind: &'static str) -> usize {
    ASKED.with_borrow(|asked| asked.get(kind).copied().unwrap_or(0))
}

/// The result of `make` for the input with the hash `stamp` and the size `weight` in bytes;
/// `kind` names the function, so two functions with the same input do not share a result. The
/// cache holds a bounded weight (VIEW-6).
pub(crate) fn memo<V: 'static>(
    kind: &'static str,
    stamp: u64,
    weight: usize,
    make: impl FnOnce() -> V,
) -> Rc<V> {
    memo_weighed(kind, stamp, || (make(), weight))
}

/// The result of `make` for the input with the hash `stamp`, as `memo`; `make` gives the weight of
/// the input with the result, so a found result costs no measure of its input.
pub(crate) fn memo_weighed<V: 'static>(
    kind: &'static str,
    stamp: u64,
    make: impl FnOnce() -> (V, usize),
) -> Rc<V> {
    let key = (kind, stamp);
    ASKED.with_borrow_mut(|asked| *asked.entry(kind).or_default() += 1);
    let found = MEMO.with_borrow_mut(|memo| memo.find(key));
    if let Some(value) = found.and_then(|hit| hit.downcast::<V>().ok()) {
        return value;
    }
    // `make` can ask the cache itself: it runs outside the borrow.
    let (value, weight) = make();
    let value = Rc::new(value);
    MADE.with_borrow_mut(|made| *made.entry(kind).or_default() += 1);
    MEMO.with_borrow_mut(|memo| memo.keep(key, (Rc::clone(&value) as Rc<dyn Any>, weight.max(1))));
    value
}

thread_local! {
    /// The lines of the editors that a hash read on this thread.
    static LINES_HASHED: cell::Cell<usize> = const { cell::Cell::new(0) };
    /// The bytes of text that the hashes of `stamp` read on this thread.
    static BYTES_HASHED: cell::Cell<usize> = const { cell::Cell::new(0) };
}

/// The hash of the lines of an editor, as `stamp`: each hash of the lines of an editor goes
/// through it, so a test sees the lines that the hashes read (BUDGET-1).
pub(crate) fn stamp_lines(lines: &[String]) -> u64 {
    LINES_HASHED.set(LINES_HASHED.get() + lines.len());
    stamp(lines)
}

/// The lines of the editors that a hash read on this thread: a test sees that a found result and
/// a move of the cursor cost no work in the size of the note (BUDGET-1).
pub fn lines_hashed() -> usize {
    LINES_HASHED.get()
}

/// The bytes of text that the hashes of the cache read on this thread: a test sees that a found
/// result hashes no text in the size of the note (BUDGET-1).
pub fn bytes_hashed() -> usize {
    BYTES_HASHED.get()
}

/// The stamp of the text of `note`: its hash; while the runtime makes the hash, the place of the
/// text with its length, the path and the time of the note, which name one text while it lives
/// (BUDGET-1).
pub(crate) fn text_stamp(note: &notes::Note) -> u64 {
    match note.text_hash() {
        Some(hash) => stamp(hash),
        None => stamp((
            &note.path,
            note.modified,
            note.shared_body().place(),
            note.body().len(),
        )),
    }
}

/// The hash of an input of the cache.
pub(crate) fn stamp(input: impl Hash) -> u64 {
    let mut hasher = Fast::default();
    input.hash(&mut hasher);
    BYTES_HASHED.set(BYTES_HASHED.get() + hasher.1);
    hasher.finish()
}

/// The hash of a long text, as `stamp` counts it: four words of eight bytes in a step, mixed side
/// by side, so that the hash of the text of a large file on an edit costs less than its copy
/// (D26-16, BUDGET-1).
pub(crate) fn stamp_text(text: &str) -> u64 {
    let bytes = text.as_bytes();
    BYTES_HASHED.set(BYTES_HASHED.get() + bytes.len());
    let (steps, rest) = bytes.as_chunks::<32>();
    let mut lanes = [
        MIX,
        MIX.rotate_left(16),
        MIX.rotate_left(32),
        MIX.rotate_left(48),
    ];
    for step in steps {
        for (lane, word) in lanes.iter_mut().zip(step.as_chunks::<8>().0) {
            *lane = fold(lane.rotate_left(23) ^ u64::from_le_bytes(*word));
        }
    }
    let mut hasher = Fast::default();
    lanes.into_iter().for_each(|lane| hasher.word(lane));
    hasher.write(rest);
    hasher.word(bytes.len() as u64);
    hasher.finish()
}

/// A hasher that takes eight bytes in a step: the input is the text of a document, and the
/// hash runs after each message. It counts the bytes of text that it took.
#[derive(Default)]
pub(crate) struct Fast(u64, usize);

const MIX: u64 = 0x9E37_79B9_7F4A_7C15;

impl Fast {
    fn word(&mut self, word: u64) {
        self.0 = fold(self.0.rotate_left(23) ^ word);
    }
}

/// The mix of a word: the high and the low half of its product with `MIX`, XORed, so that each bit
/// of the word changes bits above it and below it; a product alone changes only the bits above,
/// and a second change of a byte some bytes later could undo the first one (D26-19).
fn fold(word: u64) -> u64 {
    let product = u128::from(word) * u128::from(MIX);
    (product as u64) ^ ((product >> 64) as u64)
}

impl Hasher for Fast {
    fn write(&mut self, bytes: &[u8]) {
        self.1 += bytes.len();
        let (words, rest) = bytes.as_chunks::<8>();
        words
            .iter()
            .for_each(|word| self.word(u64::from_le_bytes(*word)));
        let rest = rest.iter().fold(bytes.len() as u64, |word, byte| {
            (word << 8) | u64::from(*byte)
        });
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
