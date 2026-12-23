//! The work of the view on this thread, which a test counts: the results that the cache of the view
//! made, the lines and the bytes that its hashes read, and the rows that the view colored. The view
//! counts here, and a test reads the counts before and after a message to see what the message cost
//! (VIEW-6, BUDGET-1). A count is no state of the application: it changes no result.
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

thread_local! {
    /// The results of each kind that the cache made on this thread, not found.
    static MADE: RefCell<HashMap<&'static str, usize>> = RefCell::default();
    /// The lines of the editors that a hash read on this thread.
    static LINES_HASHED: Cell<usize> = const { Cell::new(0) };
    /// The bytes of text that the hashes of the cache read on this thread.
    static BYTES_HASHED: Cell<usize> = const { Cell::new(0) };
    /// The rows that the view colored on this thread.
    static COLORED: Cell<usize> = const { Cell::new(0) };
    /// The rows that the windows of read mode copied on this thread.
    static WINDOWED: Cell<usize> = const { Cell::new(0) };
}

/// The cache made a result of `kind`.
pub(crate) fn made_one(kind: &'static str) {
    MADE.with_borrow_mut(|made| *made.entry(kind).or_default() += 1);
}

/// A hash read `lines` lines of an editor.
pub(crate) fn lines_read(lines: usize) {
    LINES_HASHED.set(LINES_HASHED.get() + lines);
}

/// A hash read `bytes` bytes of text.
pub(crate) fn bytes_read(bytes: usize) {
    BYTES_HASHED.set(BYTES_HASHED.get() + bytes);
}

/// The view colored a row.
pub(crate) fn row_colored() {
    COLORED.set(COLORED.get() + 1);
}

/// A window of read mode copied `rows` rows.
pub(crate) fn windowed(rows: usize) {
    WINDOWED.set(WINDOWED.get() + rows);
}

/// The results of `kind` that the cache made on this thread, not found: a test counts the renders
/// of a message.
pub fn made(kind: &'static str) -> usize {
    MADE.with_borrow(|made| made.get(kind).copied().unwrap_or(0))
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

/// The rows that the view colored so far on this thread: a test sees that a draw colors the rows
/// of its window, not of the whole text (DOC-10, BUDGET-1).
pub fn rows_colored() -> usize {
    COLORED.get()
}

/// The rows that the windows of read mode copied so far on this thread: a test sees that a draw
/// copies the rows of the screen and a screen above and below it, not of the whole text (DOC-10,
/// BUDGET-1).
pub fn rows_windowed() -> usize {
    WINDOWED.get()
}
