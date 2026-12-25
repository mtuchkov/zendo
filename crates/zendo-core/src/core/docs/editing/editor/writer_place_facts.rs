//! The read cursor as a place in the text (DOC-4, D22-2, #290): when the rows of the document are
//! new, the editor tells the parent the messages of the read view that put the cursor and the
//! selection back on their places. The parent gives the source lines, which stay borrowed: no
//! answer copies them (BUDGET-1).
use super::{Pass, Writer};
use crate::core::docs::editing::editor::{Geometry, Pos, TextPlace, read, source_to_shown_in};
use crate::core::shared::row_map::shown_to_source_in;
use std::path::{Path, PathBuf};

/// The read cursor on its row of the view, and the places in the text of the cursor and of the
/// other end of the selection: rows of blocks that are current (D22-2).
type ReadPlaces = (usize, (usize, isize), Option<(usize, isize)>);

impl Writer {
    /// The messages of the read view of the pass after new rows of the document `doc`, whose
    /// source lines are `src`: new rows of the same document, of another width or text, put the
    /// cursor and the selection back on their places; a cursor that a message moved forgets its
    /// place, and the place follows the cursor (DOC-4). A render of a window that left the rows of
    /// the cursor and of the other end as they were keeps their places: the map from a row to the
    /// text and back is not the same on each row.
    pub fn text_place_in(&self, pass: Pass, doc: &Path, src: &[String]) -> Vec<read::Msg> {
        let Some(shown) = self.document().map(|d| d.geometry().as_ref()) else {
            return Vec::new();
        };
        let view = self.seen(pass).reader();
        let above = |row: usize| {
            shown
                .kept
                .is_some_and(|(key, from)| view.at().is_some_and(|at| at.key == key) && row < from)
        };
        let kept = above(view.cursor().0) && view.anchor().is_none_or(|a| above(a.0));
        let now = (view.cursor(), view.anchor());
        let (msgs, at) = match view.at().filter(|at| at.doc == doc && at.key != shown.key) {
            Some(at) if kept => (vec![], rekeyed(at, shown.key)),
            Some(at) => put_back(shown, src, at, now),
            None => (vec![], place_of(shown, src, doc.to_path_buf(), now)),
        };
        let remember = (view.at() != Some(&at)).then_some(read::Msg::Remember(at));
        msgs.into_iter().chain(remember).collect()
    }

    /// The places of the read cursor of the pass and of the other end of the selection, when both
    /// are on rows of blocks that are current, under `head` rows of the head, which a render of
    /// other blocks keeps (D22-2).
    pub fn read_places_in(&self, pass: Pass, head: usize) -> Option<ReadPlaces> {
        let kept = self.document()?.kept();
        let place = |row: usize| {
            row.checked_sub(head)
                .filter(|&r| kept.current_in(r..r + 1))
                .and_then(|r| kept.place_of_row(r))
        };
        let v = self.seen(pass).reader();
        let anchor = match v.anchor() {
            Some(a) => Some(place(a.0)?),
            None => None,
        };
        Some((v.row(), place(v.row())?, anchor))
    }

    /// After a render of other blocks of the same text, the messages of the read view of the pass
    /// that move the cursor and the other end of the selection to the new rows of their `places`,
    /// under `head` rows of the head: the cursor keeps its row on the screen, with no map from a
    /// row to the text and back, which is not the same on each row of a table; their place in the
    /// text is the one of the new rows (DOC-4, D22-2).
    pub fn read_places_moved_in(
        &self,
        pass: Pass,
        (row, cursor, anchor): ReadPlaces,
        head: usize,
    ) -> Vec<read::Msg> {
        let Some(d) = self.document() else {
            return Vec::new();
        };
        let kept = d.kept();
        let Some(now) = kept.row_of_place(cursor).map(|r| head + r) else {
            return Vec::new();
        };
        let anchor = anchor.and_then(|a| kept.row_of_place(a)).map(|r| head + r);
        let v = self.seen(pass).reader();
        let moved = read::Msg::RowsMoved {
            scroll: (v.scroll() + now).saturating_sub(row),
            row: now,
            anchor,
        };
        // The move of the rows keeps the place: it takes the key of the new rows.
        let key = d.geometry().key;
        let remember = v
            .at()
            .filter(|at| at.key != key)
            .map(|at| read::Msg::Remember(rekeyed(at, key)));
        [moved].into_iter().chain(remember).collect()
    }
}

/// The place `at` on the rows of the key `key`.
fn rekeyed(at: &TextPlace, key: u64) -> TextPlace {
    TextPlace { key, ..at.clone() }
}

/// The cursor and the other end on the new rows, each on its place in the text with its
/// decoration; on the head they keep their rows.
fn put_back(
    shown: &Geometry,
    src: &[String],
    at: &TextPlace,
    now: (Pos, Option<Pos>),
) -> (Vec<read::Msg>, TextPlace) {
    let back = |p, lead| {
        let to = source_to_shown_in(&shown.text, &shown.rows, (&shown.code, &shown.note), src, p);
        decorated(shown, to, lead)
    };
    let cursor = if at.in_head.0 {
        now.0
    } else {
        back(at.cursor, at.lead.0)
    };
    let anchor = if at.in_head.1 {
        now.1
    } else {
        at.anchor.map(|a| back(a, at.lead.1))
    };
    (
        vec![read::Msg::PutBack { cursor, anchor }],
        rekeyed(at, shown.key),
    )
}

/// The place `(row, col)` moved back over `lead` chars of decoration, as far as the row has only
/// decoration before it.
fn decorated(shown: &Geometry, (row, col): Pos, lead: usize) -> Pos {
    let text = shown.text.get(row).map_or("", String::as_str);
    let before = text.chars().take(col).collect::<Vec<_>>();
    let decoration = before
        .iter()
        .rev()
        .take_while(|c| !c.is_alphanumeric())
        .count();
    let only = decoration == before.len();
    (
        row,
        if only {
            col - lead.min(decoration)
        } else {
            col
        },
    )
}

/// The place in the text of the cursor and of the other end, from the rows.
fn place_of(
    shown: &Geometry,
    src: &[String],
    doc: PathBuf,
    (cursor, anchor): (Pos, Option<Pos>),
) -> TextPlace {
    let to_text =
        |p| shown_to_source_in(&shown.text, &shown.rows, (&shown.code, &shown.note), src, p);
    // A place before the text of its row, on a bullet or a quote bar, keeps the chars between.
    let lead = |p: Pos, text| {
        let back = source_to_shown_in(
            &shown.text,
            &shown.rows,
            (&shown.code, &shown.note),
            src,
            text,
        );
        if back.0 == p.0 {
            back.1.saturating_sub(p.1)
        } else {
            0
        }
    };
    let (text, anchor_text) = (to_text(cursor), anchor.map(to_text));
    let lead = (
        lead(cursor, text),
        anchor.zip(anchor_text).map_or(0, |(a, t)| lead(a, t)),
    );
    let in_head = (
        cursor.0 < shown.head,
        anchor.is_some_and(|a| a.0 < shown.head),
    );
    TextPlace {
        doc,
        key: shown.key,
        cursor: text,
        anchor: anchor_text,
        in_head,
        lead,
    }
}

#[cfg(test)]
#[path = "writer_place_facts_tests.rs"]
mod tests;
