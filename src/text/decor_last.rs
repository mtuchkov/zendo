//! The last kinds of the lines of a document (VIEW-7): while the new kinds of an edited chunk are on
//! their way, the view shows the last kinds of each line, under its text, so that a line that moved
//! keeps its own; and the line that an edit changed has the last kinds of its place.
use super::*;

impl Decor {
    /// The last kinds of the line `line` of the document `doc` in `lang`: what the view shows on
    /// it until its new kinds come, also after the line moved (VIEW-7). A line that never had
    /// kinds in its document has none.
    pub fn last(&self, lang: &str, every: bool, doc: u64, line: &str) -> Option<&Kinds> {
        self.last.get(line_key(lang, every, doc, line))
    }

    /// The last kinds of the line at the place `at` of the document `doc` in `lang`: what the view
    /// shows on the line that an edit changed until its new kinds come (VIEW-7).
    pub fn last_at(&self, lang: &str, every: bool, doc: u64, at: usize) -> Option<&Kinds> {
        self.last.get(place_key(lang, every, doc, at))
    }

    /// The kinds `kinds` of the chunk `c` of the ask are the last kinds of its lines, under their
    /// text and under their place.
    pub(super) fn keep_last(&mut self, ask: &Ask, c: usize, kinds: ChunkKinds) {
        for (k, (line, kinds)) in ask.lines(c).zip(kinds.iter()).enumerate() {
            let weight = 24 + 16 * kinds.len();
            self.last.put(line_key(&ask.lang, ask.every, ask.doc, line), kinds.clone(), weight);
            self.last.put(place_key(&ask.lang, ask.every, ask.doc, ask.first + c * CHUNK + k), kinds.clone(), weight);
        }
    }
}

/// The key of the last kinds of the line `line` of the document `doc` in `lang`.
fn line_key(lang: &str, every: bool, doc: u64, line: &str) -> u64 {
    crate::core::ui::stamp((lang, every, doc, line))
}

/// The key of the last kinds of the line at the place `at` of the document `doc` in `lang`.
fn place_key(lang: &str, every: bool, doc: u64, at: usize) -> u64 {
    crate::core::ui::stamp((lang, every, doc, "at", at))
}
