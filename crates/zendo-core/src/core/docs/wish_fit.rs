//! The rows of the read view and of write mode that the fit of the screen asks of the docs group,
//! which the group decides with its own facts (ADR 0048, rule 2; DOC-1, DOC-7, DOC-10, DOC-25):
//! the root gives what its plan of the screen holds (the key of the rows, the head, the width and
//! the height), and the group chooses the text, whether its rows render again, and the rows that
//! must be current.
use super::{Docs, Msg, Out};
use crate::core::shared::At;
use crate::core::shared::editor_io::{Body, Change};
use crate::core::shared::read_place::Pass;
use crate::text::markdown;
use std::ops::Range;

/// A fit of the rows of the note pane or of the float, from the plan of the screen. `plain_past`
/// is the size past which a note shows as plain rows (A6W-121).
#[derive(Debug)]
pub enum Fit {
    /// The note pane holds the open document of the library, not the version that the user peeks
    /// at, when it holds another one (DOC-1, FILES-45).
    Hold,
    /// The answer of an open came: the note pane holds the open document as `Hold` does, unless
    /// write mode is on (DOC-1, DOC-9).
    HoldRead,
    /// Read mode: the rows `rows` of the document that shows, under the key `key` with the head
    /// rows `head`, for a column of `width`; `stamp` is the stamp of its text. A text that the
    /// rows have, or that the note pane holds, is not copied (D22-3, BUDGET-1).
    Read {
        key: u64,
        head: Vec<String>,
        width: usize,
        rows: Range<usize>,
        stamp: u64,
        plain_past: u64,
    },
    /// Write mode of the pass, in a column of `width` and `height` rows with the margin `margin`
    /// after them, with the cursor line `live`: the live block follows the cursor; rows of another
    /// key render the window of the view (DOC-7, DOC-10, DOC-25, MODEL-7).
    Written {
        pass: Pass,
        key: u64,
        width: usize,
        height: usize,
        margin: usize,
        live: (usize, bool),
        plain_past: u64,
    },
    /// Write mode of the pass: the rows `rows` of the text of its editor render under the key
    /// `key`, for a column of `width`, with the cursor line `live` (DOC-7, DOC-25).
    WrittenRows {
        pass: Pass,
        key: u64,
        width: usize,
        rows: Range<usize>,
        live: (usize, bool),
        plain_past: u64,
    },
}

/// The rows of write mode to render: the key, the width, the rows and the cursor line.
type Rows = (u64, usize, Range<usize>, (usize, bool));

impl Docs {
    /// The fit that the root asks: the group decides it with its facts.
    pub(super) fn fit(&mut self, fit: Fit, at: At) -> Vec<Out> {
        match fit {
            Fit::Hold => self.hold_document(at),
            Fit::HoldRead if self.writing() => Vec::new(),
            Fit::HoldRead => self.hold_document(at),
            Fit::Read {
                key,
                head,
                width,
                rows,
                stamp,
                plain_past,
            } => self.fit_read((key, head), (width, rows), (stamp, plain_past), at),
            Fit::Written {
                pass,
                key,
                width,
                height,
                margin,
                live,
                plain_past,
            } => match self.written_live_in(pass, key) {
                Some(now) if now == Some(live) => Vec::new(),
                Some(_) => self.route(Msg::editor_live(live).in_pass(pass), at),
                None => {
                    let rows = self.window_in(pass, height, margin);
                    self.fit_written(pass, (key, width, rows, live), plain_past, at)
                }
            },
            Fit::WrittenRows {
                pass,
                key,
                width,
                rows,
                live,
                plain_past,
            } => self.fit_written(pass, (key, width, rows, live), plain_past, at),
        }
    }

    /// The rows of the view that must be current for a screen of `height` rows of the editor of
    /// the pass: the screen, the margin `margin` after it, and a screen above it, which holds the
    /// head (DOC-10, DOC-25).
    pub fn window_in(&self, pass: Pass, height: usize, margin: usize) -> Range<usize> {
        let scroll = self.read_scroll_in(pass);
        scroll.saturating_sub(height)..scroll + height + margin
    }

    /// The note pane holds the open document, when it holds another one: a load that changes the
    /// open document reaches the held text as a change of the library (`Docs::loaded`).
    fn hold_document(&mut self, at: At) -> Vec<Out> {
        let Some(path) = self.library_view().current.cloned() else {
            return Vec::new();
        };
        if self.held_version().is_some_and(|(held, _)| held == path) {
            return Vec::new();
        }
        let Some(text) = self.text_of(&path) else {
            return Vec::new();
        };
        let text = text.trim_end_matches('\n').to_string();
        self.route(Msg::editor_hold(path, text), at)
    }

    /// The text that read mode shows under the key and the head rows, for the column of `width`,
    /// with the rows `rows` current. A render of a window under the same key copies no line: the
    /// model has the text (D22-3); nor does a new head or width of the text of before, as the
    /// recap shown or a resize (BUDGET-1). A text that the note pane holds is read from its editor
    /// (DOC-1).
    fn fit_read(
        &mut self,
        (key, head): (u64, Vec<String>),
        (width, rows): (usize, Range<usize>),
        (stamp, plain_past): (u64, u64),
        at: At,
    ) -> Vec<Out> {
        let Some(note) = self.note_facts() else {
            return Vec::new();
        };
        let path = note.path.to_path_buf();
        let same = self.read_same_text(key, stamp, &path);
        let peeks = self.library_view().peek.is_some();
        let held = self.held_lines(&path).filter(|_| !peeks).map(|(l, _)| l);
        let src = match held {
            _ if same => Vec::new(),
            Some(_) => Vec::new(),
            None => note.body.lines().map(source).collect(),
        };
        let body = Some(Body {
            stamp,
            held: held.is_some(),
            plain: note.body.len() as u64 > plain_past,
        });
        let change = Change {
            key,
            path,
            src,
            body,
            width,
            head,
            limit: Some(rows),
            live: None,
        };
        self.route(Msg::editor_document(Box::new(change)), at)
    }

    /// The text of the editor of the pass under the key, for the column of the width, with the
    /// rows current: the model renders from the first block that changed, which the editor names,
    /// or with the same key, makes the blocks of the rows current; no line is copied into the
    /// message (DOC-7). The size of the note says whether it shows as plain rows.
    fn fit_written(
        &mut self,
        pass: Pass,
        (key, width, rows, live): Rows,
        past: u64,
        at: At,
    ) -> Vec<Out> {
        let path = self.path_in(pass).cloned().unwrap_or_default();
        let len = self
            .note_facts()
            .filter(|n| n.path == path.as_path())
            .map_or(0, |n| n.body.len());
        let change = Change {
            key,
            path,
            src: Vec::new(),
            body: Some(Body {
                plain: len as u64 > past,
                ..Body::default()
            }),
            width,
            head: Vec::new(),
            limit: Some(rows),
            live: Some(live),
        };
        self.route(Msg::editor_written(Box::new(change)).in_pass(pass), at)
    }
}

/// A source line of read mode, with no mark.
fn source(line: &str) -> (String, markdown::Mark) {
    (line.to_string(), markdown::Mark::None)
}

#[cfg(test)]
#[path = "wish_fit_tests.rs"]
mod tests;
