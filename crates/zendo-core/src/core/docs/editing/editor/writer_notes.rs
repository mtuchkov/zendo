//! The annotations of the document of the note pane (DOC-19 to DOC-24): the writer asks for them,
//! applies an answer only with the ticket of its latest ask, for the document and the version of
//! the text of that ask, and the read view holds to the text when the rows move. The tickets come
//! from one field for the life of the writer, so that a new document of the same file never takes
//! a ticket again; an ask whose document goes away ends with it (D28-9).
use super::Writer;
use crate::core::docs::editing::editor::{Annotated, Comments, Moved};
use crate::core::shared::{Latest, Ticket};

/// The ask of annotations that waits, with the version of the text that it is for.
#[derive(Debug, Default)]
pub(in crate::core::docs::editing::editor) struct Asks {
    latest: Latest<()>,
    asked: Option<(Ticket, u64)>,
}

impl Writer {
    /// The ask of annotations that waits: its ticket and the version of the text, which the
    /// source gives back with its answer (DOC-24).
    #[cfg(any(test, feature = "testing"))]
    pub fn annotations_asked(&self) -> Option<(Ticket, u64)> {
        self.asks.asked.filter(|_| self.asks.latest.is_waiting())
    }

    /// The core asks for the annotations of the document of the note pane, with the places
    /// `reserve` of the structure reserved at once (DOC-20). The ask that it replaces gets no
    /// answer: no source runs a task for it that a command could cancel.
    pub(in crate::core::docs::editing::editor) fn ask_annotations(
        &mut self,
        reserve: &[(usize, usize)],
    ) {
        let Some(d) = self.document.as_mut() else {
            return;
        };
        let (ticket, _replaced) = self.asks.latest.start();
        self.asks.asked = Some((ticket, d.kept().edits()));
        let moved = d.reserve(reserve);
        self.annotations_moved(&moved);
    }

    /// The answer of a source of annotations, which applies only to the document of the note
    /// pane, with the ticket of the latest ask and the version of the text now (DOC-24).
    pub(in crate::core::docs::editing::editor) fn annotated(&mut self, answer: Annotated) {
        let Some(d) = self.document.as_mut() else {
            return;
        };
        let current = answer.path == d.path() && answer.version == d.kept().edits();
        if !current || !self.asks.latest.resolve(answer.ticket, ()) {
            return;
        }
        let moved = d.annotate(answer.annotations);
        self.annotations_moved(&moved);
    }

    /// The comments of documentation of the document of the note pane, for the version of its text
    /// that the server read, or none, which clears them (FILES-119, FILES-120). When the rows move,
    /// the screen holds to the text of its top row, and the cursor and the other end of the
    /// selection to their lines (FILES-124, DOC-21).
    pub(in crate::core::docs::editing::editor) fn commented(&mut self, comments: Comments) {
        let Some(d) = self.document.as_mut().filter(|d| {
            d.path() == comments.path
                && (comments.version.is_none() || d.version() == comments.version)
        }) else {
            return;
        };
        let (head, v) = (d.head_rows(), &self.reader);
        let places = {
            let place = |r: usize| r.checked_sub(head).and_then(|r| d.kept().place_of_row(r));
            (
                place(v.scroll()),
                place(v.row()),
                v.anchor().map(|a| (place(a.0), a.0)),
            )
        };
        let Some((from, to)) = d.comment(comments).keys else {
            return;
        };
        let kept = d.kept();
        let row = |place: Option<(usize, isize)>, old: usize| {
            place
                .and_then(|p| kept.row_of_place(p))
                .map_or(old, |r| head + r)
        };
        let (top, cursor, anchor) = places;
        let (scroll, now, other) = (
            row(top, v.scroll()),
            row(cursor, v.row()),
            anchor.map(|(p, old)| row(p, old)),
        );
        self.reader.rows_moved(scroll, now, other);
        self.reader.rekey(from, to);
    }

    /// The document of the note pane goes, or is another one: the ask for it ends (TICKET-7).
    pub(in crate::core::docs::editing::editor) fn end_asks(&mut self) {
        self.asks.latest.cancel();
    }

    /// New annotations moved the rows: the scroll holds to the text of the top row of the screen,
    /// and the cursor and the other end of the selection to their text (DOC-21); their places in
    /// the text are the places on the new rows.
    fn annotations_moved(&mut self, moved: &Moved) {
        let Some(head) = self
            .document
            .as_ref()
            .map(super::super::Document::head_rows)
        else {
            return;
        };
        let row = |r: usize| {
            if r < head {
                r
            } else {
                head + moved.row(r - head)
            }
        };
        let v = &mut self.reader;
        let (scroll, cursor, anchor) =
            (row(v.scroll()), row(v.row()), v.anchor().map(|a| row(a.0)));
        v.rows_moved(scroll, cursor, anchor);
        if let Some((from, to)) = moved.keys {
            v.rekey(from, to);
        }
    }
}
