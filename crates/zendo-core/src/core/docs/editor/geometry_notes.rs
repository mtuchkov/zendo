//! The annotations of the document of the read view (DOC-19 to DOC-24): the core asks a source for
//! them with the places that the structure knows reserved, synchronously, and the answer of the
//! source gives only their content there (DOC-20). The writer applies an answer only with the
//! ticket of the latest ask and the version of the text now (DOC-24); then read mode makes its
//! rows again from the rows of before (BUDGET-1).
use super::{Document, make, rows_key};
use crate::core::shared::Ticket;
use crate::text::markdown::Annotation;
use std::mem;
use std::ops::Range;
use std::path::PathBuf;
use std::rc::Rc;

/// The answer of a source of annotations: of the document `path`, to the ask `ticket`, for the text
/// of the version `version` (DOC-24).
#[derive(Clone, Debug)]
pub struct Annotated {
    pub path: PathBuf,
    pub ticket: Ticket,
    pub version: u64,
    pub annotations: Vec<Annotation>,
}

/// The comments of documentation of the code file `path` from its language server: their lines in
/// the version `version` of the text that the server read, or none, which clears them, and the
/// rows of the view from the top that must be current (DOC-10, FILES-119, FILES-120).
#[derive(Clone, Debug)]
pub struct Comments {
    pub path: PathBuf,
    pub version: Option<u64>,
    pub lines: Vec<Range<usize>>,
    pub rows: Range<usize>,
}

/// What new annotations changed in the rows of the body: the old row after each annotation that
/// changed its size and the rows that it gained (DOC-21); and the key of the rows before and now,
/// when read mode made its rows again.
#[derive(Debug, Default)]
pub struct Moved {
    pub shifts: Vec<(usize, isize)>,
    pub keys: Option<(u64, u64)>,
}

impl Moved {
    /// The row of the body `row` of before in the rows now: moved by each annotation above it that
    /// changed its size; a row of such an annotation stays.
    pub fn row(&self, row: usize) -> usize {
        self.shifts
            .iter()
            .filter(|(at, _)| *at <= row)
            .fold(row, |r, (_, by)| r.saturating_add_signed(*by))
    }
}

impl Document {
    /// The places `places` of the structure, a source line and its rows: their rows are there at
    /// once, empty (DOC-20).
    pub(in crate::core::docs::editor) fn reserve(&mut self, places: &[(usize, usize)]) -> Moved {
        let shifts = self.kept.reserve(places);
        self.reannotated(shifts)
    }

    /// The annotations `annotations` of an answer that applies: they fill the rows of the places
    /// that have rows, as many as there are, and take the places of their lines (DOC-20, DOC-21).
    pub(in crate::core::docs::editor) fn annotate(
        &mut self,
        annotations: Vec<Annotation>,
    ) -> Moved {
        let shifts = self.kept.annotate(annotations);
        self.reannotated(shifts)
    }

    /// The comments of documentation `comments`: their lines render again up to the end of the rows
    /// that must be current, and read mode makes its rows again (FILES-119, FILES-124).
    pub(in crate::core::docs::editor) fn comment(&mut self, comments: Comments) -> Moved {
        let head = self.head.len();
        let rows = comments.rows.start.saturating_sub(head)..comments.rows.end.saturating_sub(head);
        if !self
            .kept
            .comment(comments.lines, comments.version, Some(rows))
        {
            return Moved::default();
        }
        self.reannotated(Vec::new())
    }

    /// The annotations changed, and moved the rows by `shifts`: read mode makes its rows again,
    /// from the rows of before, with a new key under the same text (DOC-19).
    fn reannotated(&mut self, shifts: Vec<(usize, isize)>) -> Moved {
        // The rows are of the last change of the blocks when no annotation changed.
        let same = self.geometry.blocks == Some(self.kept.remade().number);
        // Write mode has no rows of read mode (DOC-19).
        if same || self.geometry.blocks.is_none() {
            return Moved { shifts, keys: None };
        }
        let keys = (
            rows_key(self.key, self.extended),
            rows_key(self.key, self.extended + 1),
        );
        self.extended += 1;
        let base = mem::take(&mut self.geometry);
        self.geometry = Rc::new(make::geometry(
            Some(base),
            &self.kept,
            &self.head,
            keys.1,
            Some(keys.0),
        ));
        self.kept.anchor_rows();
        self.made += 1;
        Moved {
            shifts,
            keys: Some(keys),
        }
    }
}

#[cfg(test)]
#[path = "geometry_notes_tests.rs"]
mod tests;
