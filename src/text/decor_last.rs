//! The last kinds of the lines of a document (VIEW-7): while the new kinds of an edited chunk are on
//! their way, the view shows the last kinds of each line, under its text, so that a line that moved
//! keeps its own; and the line that an edit changed has the last kinds of its place.
use super::{Ask, CHUNK, ChunkKinds, Decor, Kinds};
use crate::text::memo;

impl Decor {
    /// The last kinds of the line `line` of the document `doc` in `lang`: what the view shows on
    /// it until its new kinds come, also after the line moved (VIEW-7). A line that never had
    /// kinds in its document has none.
    pub fn last(&self, lang: &str, every: bool, doc: u64, line: &str) -> Option<&Kinds> {
        self.last.get(line_key(lang, every, doc, line))
    }

    /// The last kinds of the line at the place `at` of the document `doc` in `lang`, whose text is
    /// now `line`: what the view shows on the line that an edit changed until its new kinds come
    /// (VIEW-7). Only an edit of the line that was there: a line that came to the place, as a
    /// pasted one, has none, and the kinds of the line that moved down stay off it.
    pub fn last_at(
        &self,
        lang: &str,
        every: bool,
        doc: u64,
        (at, line): (usize, &str),
    ) -> Option<&Kinds> {
        self.places
            .get(place_key(lang, every, doc, at))
            .filter(|(was, _)| one_edit(was, line))
            .map(|(_, kinds)| kinds)
    }

    /// The kinds `kinds` of the chunk `c` of the ask are the last kinds of its lines, under their
    /// text and under their place.
    pub(super) fn keep_last(&mut self, ask: &Ask, c: usize, kinds: ChunkKinds) {
        for (k, (line, kinds)) in ask.lines(c).zip(kinds.iter()).enumerate() {
            let weight = 24 + 16 * kinds.len();
            self.last.put(
                line_key(&ask.lang, ask.every, ask.doc, line),
                kinds.clone(),
                weight,
            );
            self.places.put(
                place_key(&ask.lang, ask.every, ask.doc, ask.first + c * CHUNK + k),
                (line.to_string(), kinds.clone()),
                weight + line.len(),
            );
        }
    }
}

/// The key of the last kinds of the line `line` of the document `doc` in `lang`.
fn line_key(lang: &str, every: bool, doc: u64, line: &str) -> u64 {
    memo::stamp((lang, every, doc, line))
}

/// The key of the last kinds of the line at the place `at` of the document `doc` in `lang`.
fn place_key(lang: &str, every: bool, doc: u64, at: usize) -> u64 {
    memo::stamp((lang, every, doc, "at", at))
}

/// Whether `now` is `was` with one span of chars changed: a typed, a deleted or a replaced span. The
/// chars before the span and after it are the same, and they are all the chars of the shorter one.
fn one_edit(was: &str, now: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (was.chars().collect(), now.chars().collect());
    let head = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let tail = a[head..]
        .iter()
        .rev()
        .zip(b[head..].iter().rev())
        .take_while(|(x, y)| x == y)
        .count();
    head + tail >= a.len().min(b.len())
}
