//! The text of a file: the byte offset of a place that a span gives, and the edits by offsets.

use proc_macro2::{LineColumn, Span};
use std::iter;

/// The byte offset of the start of each line of a text.
pub struct Offsets {
    starts: Vec<usize>,
}

impl Offsets {
    pub fn of(text: &str) -> Self {
        let starts = iter::once(0)
            .chain(text.match_indices('\n').map(|(at, _)| at + 1))
            .collect();
        Self { starts }
    }

    /// The byte offset in `text` of the place `at`, whose column counts characters.
    pub fn at(&self, text: &str, at: LineColumn) -> usize {
        let start = self.starts[at.line - 1];
        let line = &text[start..];
        start
            + line
                .char_indices()
                .nth(at.column)
                .map_or(line.len(), |(offset, _)| offset)
    }

    /// The byte offsets of the start and of the end of `span`.
    pub fn range(&self, text: &str, span: Span) -> (usize, usize) {
        (self.at(text, span.start()), self.at(text, span.end()))
    }

    /// The offset of the start of the line of `at`, and the spaces before its first character.
    pub fn line_of(&self, text: &str, at: usize) -> (usize, String) {
        let start = self.starts[self.starts.partition_point(|s| *s <= at) - 1];
        let indent = text[start..]
            .chars()
            .take_while(|c| *c == ' ' || *c == '\t')
            .collect();
        (start, indent)
    }

    /// The offset of the end of the line of `at`, before its `\n`.
    pub fn line_end(&self, text: &str, at: usize) -> usize {
        text[at..].find('\n').map_or(text.len(), |n| at + n)
    }
}

/// The text from `from` to `to` replaced with `with`; an insertion has `from == to`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Edit {
    pub from: usize,
    pub to: usize,
    pub with: String,
}

/// `text` with the `edits`, which do not overlap.
pub fn apply(text: &str, mut edits: Vec<Edit>) -> String {
    edits.sort();
    let mut out = String::with_capacity(text.len());
    let mut done = 0;
    for edit in edits {
        assert!(
            edit.from >= done,
            "the edits overlap at byte {}: {:?}",
            edit.from,
            edit.with
        );
        out.push_str(&text[done..edit.from]);
        out.push_str(&edit.with);
        done = edit.to;
    }
    out.push_str(&text[done..]);
    out
}
