//! The limits of the trash of zendo, in one place: the runtime keeps the trash within them, and
//! the questions of a delete name them (FILES-142, FILES-144).

/// The trash holds at most this many bytes; the oldest items go first (FILES-144).
pub const TOTAL: u64 = 1 << 30;

/// One item, a file or a folder with all that it holds, holds at most this many bytes: a quarter
/// of the trash, so that one item cannot push all others out (FILES-142).
pub const ITEM: u64 = TOTAL / 4;

/// `ITEM` in the words of the question of a delete: `256 MB` (FILES-142).
pub fn item_words() -> String {
    format!("{} MB", ITEM >> 20)
}
