//! The geometry of the read view of the open document in the model (DOC-2): the head rows and the
//! blocks of the body with their rows after the wrap, with no style of the theme (DOC-3). `update`
//! renders again only the blocks that changed (DOC-7), and the lines of a code file (DOC-8).
use crate::text::markdown::{Kept, Mark};
use std::rc::Rc;

/// The rows of the read view of a document at one width.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Geometry {
    /// What the rows are of: the document, its text, its head and the width.
    pub key: u64,
    /// The rows as plain text.
    pub text: Vec<String>,
    /// The row of each source line.
    pub rows: Vec<usize>,
    /// The words of prose of each row.
    pub words: Vec<usize>,
    /// The rows of the head above the text: the title, the date, the recap.
    pub head: usize,
    /// The source line and the char where each row starts, one for each row; none on the head
    /// (NOTE-31), and none in the rows of the cache of the view, which stand in for a stale model.
    pub starts: Vec<Option<(usize, usize)>>,
    /// Whether each row is code, whose spaces and bars are text; the head is not (NOTE-28).
    pub code: Vec<bool>,
}

/// The document of the read view: its blocks and its geometry.
pub struct Document {
    path: std::path::PathBuf,
    kept: Kept,
    geometry: Rc<Geometry>,
}

impl Document {
    /// The document `path` with the body `src` at `width`, under the head rows `head`: the blocks
    /// of the document of before stay where they are the same.
    pub(crate) fn update(before: Option<Document>, change: Change) -> Document {
        let Change { key, path, src, width, head, limit } = change;
        let fresh = || if crate::text::code::is_code(&path) { Kept::code() } else { Kept::new(true) };
        let mut kept = before.filter(|d| d.path == path).map_or_else(fresh, |d| d.kept);
        let first = head.len();
        kept.update(&src, width, limit.map(|l| l.saturating_sub(first)));
        let mut text = head;
        text.extend(kept.text());
        let rows = kept.rows().into_iter().map(|r| r + first).collect();
        let mut words = vec![0; first];
        words.extend(kept.words());
        let starts = std::iter::repeat_n(None, first).chain(kept.starts()).collect();
        let code = std::iter::repeat_n(false, first).chain(kept.code_rows()).collect();
        Document { path, kept, geometry: Rc::new(Geometry { key, text, rows, words, head: first, starts, code }) }
    }

    /// The document `path` with the blocks that its open made: its geometry comes with the first
    /// change, which finds the blocks the same (DOC-9).
    pub(crate) fn of(path: std::path::PathBuf, kept: Kept) -> Document {
        Document { path, kept, geometry: Rc::new(Geometry::default()) }
    }

    pub fn geometry(&self) -> &Rc<Geometry> {
        &self.geometry
    }

    /// The blocks rendered so far: a test counts the work of an edit (DOC-7).
    pub fn renders(&self) -> usize {
        self.kept.renders()
    }
}

#[cfg(test)]
#[path = "geometry_tests.rs"]
mod tests;

/// A new text, head or width of the document of the read view.
#[derive(Clone, Debug)]
pub struct Change {
    pub key: u64,
    pub path: std::path::PathBuf,
    pub src: Vec<(String, Mark)>,
    pub width: usize,
    pub head: Vec<String>,
    /// The rows from the top that must be current: the end of the screen and the margin; none
    /// for all of them (DOC-10).
    pub limit: Option<usize>,
}
