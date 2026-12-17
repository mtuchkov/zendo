//! The hash and the line count of the text of a note, and the counters that a test reads to see
//! that a step reads no byte of a note (BUDGET-1).
//!
//! The counters are test instrumentation, as `text::counts` is: only tests read them (the test
//! programs of `tests/` also, so they are not `cfg(test)`), and no code of the product reads or
//! decides by them. The core writes them on its own thread; they are no state of a model.
use crate::text::fnv;
use std::cell;

thread_local! {
    static READ: cell::Cell<usize> = const { cell::Cell::new(0) };
    static DIGESTED: cell::Cell<usize> = const { cell::Cell::new(0) };
}

/// The SHA-256 of the bytes of a file, as the base of a write keeps it (WRITE-13).
pub fn digest(bytes: &[u8]) -> [u8; 32] {
    use sha2::Digest;
    DIGESTED.set(DIGESTED.get() + bytes.len());
    sha2::Sha256::digest(bytes).into()
}

/// The bytes that `digest` read on this thread: a test sees that a save in the core makes no hash
/// of its base (BUDGET-1).
pub fn bytes_digested() -> usize {
    DIGESTED.get()
}

/// The bytes of the texts of notes that a hash or a count of the lines read on this thread: a test
/// sees that a step of the core reads no note (BUDGET-1).
pub fn bytes_read() -> usize {
    READ.get()
}

/// The hash of the text of a note, as the recap keeps it of the text that it read.
pub fn hash_text(text: &str) -> String {
    READ.set(READ.get() + text.len());
    fnv::hash(text)
}

/// The lines of `text`, as `str::lines` counts them.
pub fn lines_of(text: &str) -> usize {
    READ.set(READ.get() + text.len());
    text.bytes().filter(|b| *b == b'\n').count()
        + usize::from(!text.is_empty() && !text.ends_with('\n'))
}
