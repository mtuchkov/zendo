//! The annotations of the document of the read view (DOC-19 to DOC-24): the core asks a source for
//! them with the places that the structure knows reserved, synchronously, and the answer of the
//! source gives only their content there (DOC-20). An answer applies only with the ticket of the
//! latest ask and the version of the text now (DOC-24); then read mode makes its rows again from
//! the rows of before (BUDGET-1).
use super::{Document, make, rows_key};
use crate::core::shared::{Latest, Ticket};
use crate::text::ink::Row;
use crate::text::markdown::Annotation;
use std::rc::Rc;

/// The answer of a source of annotations: of the document `path`, to the ask `ticket`, for the text
/// of the version `version` (DOC-24).
#[derive(Clone, Debug)]
pub struct Annotated {
    pub path: std::path::PathBuf,
    pub ticket: Ticket,
    pub version: u64,
    pub annotations: Vec<Annotation>,
}

/// The ask of annotations that waits, with the version of the text that it is for.
#[derive(Debug, Default)]
pub(super) struct Asks {
    latest: Latest<()>,
    asked: Option<(Ticket, u64)>,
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
        self.shifts.iter().filter(|(at, _)| *at <= row).fold(row, |r, (_, by)| r.saturating_add_signed(*by))
    }
}

impl Document {
    /// The ask of annotations that waits: its ticket and the version of the text, which the
    /// source gives back with its answer (DOC-24).
    pub fn annotations_asked(&self) -> Option<(Ticket, u64)> {
        self.asks.asked.filter(|_| self.asks.latest.is_waiting())
    }

    /// The core asks a source for the annotations of the text now, with the places `reserve` of
    /// the structure, a source line and its rows: their rows are there at once, empty (DOC-20).
    pub(in crate::core::editor) fn ask_annotations(&mut self, reserve: &[(usize, usize)]) -> Moved {
        let (ticket, _) = self.asks.latest.start();
        self.asks.asked = Some((ticket, self.kept.edits()));
        let now = self.kept.annotations();
        let new = reserve.iter().filter(|(line, _)| now.binary_search_by_key(line, |n| n.line).is_err());
        let new: Vec<Annotation> = new.map(|&(line, size)| Annotation { line, rows: vec![Row::default(); size], click: 0 }).collect();
        if new.is_empty() {
            return Moved::default();
        }
        let all = now.iter().cloned().chain(new).collect();
        self.reannotate(all)
    }

    /// The answer `answer` of a source: with the ticket of the latest ask and for the text now, its
    /// annotations fill the rows of the places that have rows, as many as there are, and add the
    /// others (DOC-20, DOC-24); else it is dropped, and none.
    pub(in crate::core::editor) fn annotated(&mut self, answer: Annotated) -> Option<Moved> {
        let current = answer.path == self.path && answer.version == self.kept.edits();
        if !current || !self.asks.latest.resolve(answer.ticket, ()) {
            return None;
        }
        let mut all = self.kept.annotations().to_vec();
        let mut new = Vec::new();
        for a in answer.annotations {
            match all.binary_search_by_key(&a.line, |n| n.line) {
                Ok(i) => {
                    let size = all[i].rows.len();
                    all[i] = Annotation { rows: a.rows, ..a };
                    all[i].rows.resize(size, Row::default());
                }
                Err(_) => new.push(a),
            }
        }
        all.extend(new);
        Some(self.reannotate(all))
    }

    /// The annotations are `all` now: read mode makes its rows again, from the rows of before, with
    /// a new key under the same text (DOC-19).
    fn reannotate(&mut self, all: Vec<Annotation>) -> Moved {
        let shifts = self.kept.annotate(all);
        if self.version.is_some() || self.geometry.blocks.is_none() {
            return Moved { shifts, keys: None };
        }
        let keys = (rows_key(self.key, self.extended), rows_key(self.key, self.extended + 1));
        self.extended += 1;
        let base = std::mem::take(&mut self.geometry);
        self.geometry = Rc::new(make::geometry(Some(base), &self.kept, &self.head, keys.1, Some(keys.0)));
        self.made += 1;
        Moved { shifts, keys: Some(keys) }
    }
}

#[cfg(test)]
#[path = "geometry_notes_tests.rs"]
mod tests;
