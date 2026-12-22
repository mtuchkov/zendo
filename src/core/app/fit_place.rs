//! The read cursor as a place in the text (DOC-4): the fit puts the cursor and the selection back
//! on their places when the rows of the document are new.
use super::{App, Commands, Pass};
use crate::core::app::{cursor_map, files_apply, info};
use crate::core::editor::{Pos, TextPlace, read};
use crate::core::{docs, editor, ui};
use std::path::PathBuf;

/// The read cursor is a place in the text (DOC-4): new rows of the same document, of another
/// width or text, put the cursor and the selection back on their places; a message of the reader
/// that moved the cursor in the update forgets its place, and the place follows the cursor.
pub(super) fn keep_text_place(
    app: &mut App,
    cmds: &mut Commands,
    pass: Pass,
    shown: &editor::Geometry,
) {
    let Some(note) = info::note_facts(app) else {
        return;
    };
    let doc = note.path.to_path_buf();
    // The lines as they are: no list of them is made for a key (BUDGET-1).
    let lines = ui::doc_lines(app, pass, &note);
    let src: &[String] = &lines;
    let view = app.docs.writer().seen(pass).reader();
    // A render of a window that left the rows of the cursor and of the other end as they were
    // keeps their places: the map from a row to the text and back is not the same on each row.
    let above = |row: usize| {
        shown
            .kept
            .is_some_and(|(key, from)| view.at().is_some_and(|at| at.key == key) && row < from)
    };
    let kept = above(view.cursor().0) && view.anchor().is_none_or(|a| above(a.0));
    let (msgs, at) = match view.at().filter(|at| at.doc == doc && at.key != shown.key) {
        Some(at) if kept => (
            vec![],
            TextPlace {
                key: shown.key,
                ..at.clone()
            },
        ),
        Some(at) => put_back(shown, src, at, (view.cursor(), view.anchor())),
        None => (
            vec![],
            place_of(shown, src, doc, (view.cursor(), view.anchor())),
        ),
    };
    let msgs = msgs
        .into_iter()
        .chain((view.at() != Some(&at)).then_some(read::Msg::Remember(at)));
    for msg in msgs.collect::<Vec<_>>() {
        files_apply::docs_msg(app, cmds, docs::Msg::Reader(super::of_pass(pass, msg)));
    }
}

/// The cursor and the other end on the new rows, each on its place in the text with its
/// decoration; on the head they keep their rows.
fn put_back(
    shown: &editor::Geometry,
    src: &[String],
    at: &TextPlace,
    now: (Pos, Option<Pos>),
) -> (Vec<read::Msg>, TextPlace) {
    let back = |p, lead| {
        decorated(
            shown,
            cursor_map::source_to_shown_in(
                &shown.text,
                &shown.rows,
                (&shown.code, &shown.note),
                src,
                p,
            ),
            lead,
        )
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
        TextPlace {
            key: shown.key,
            ..at.clone()
        },
    )
}

/// The place `(row, col)` moved back over `lead` chars of decoration, as far as the row has only
/// decoration before it.
fn decorated(shown: &editor::Geometry, (row, col): Pos, lead: usize) -> Pos {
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
    shown: &editor::Geometry,
    src: &[String],
    doc: PathBuf,
    (cursor, anchor): (Pos, Option<Pos>),
) -> TextPlace {
    use crate::core::app::cursor_map::{shown_to_source_in, source_to_shown_in};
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

/// The read cursor on its row of the view, and the places in the text of the cursor and of the
/// other end of the selection: rows of blocks that are current, under `head` rows of the head.
pub(super) type ReadPlaces = (usize, (usize, isize), Option<(usize, isize)>);

/// The places of the read cursor and of the other end of the selection, when both are on rows of
/// blocks that are current, which a render of other blocks keeps (D22-2).
pub(super) fn read_places(app: &App, pass: Pass, head: usize) -> Option<ReadPlaces> {
    let kept = app.docs.writer().seen(pass).document()?.kept();
    let place = |row: usize| {
        row.checked_sub(head)
            .filter(|&r| kept.current_in(r..r + 1))
            .and_then(|r| kept.place_of_row(r))
    };
    let v = app.docs.writer().seen(pass).reader();
    let anchor = match v.anchor() {
        Some(a) => Some(place(a.0)?),
        None => None,
    };
    Some((v.row(), place(v.row())?, anchor))
}

/// After a render of other blocks of the same text, the read cursor and the other end of the
/// selection go to the new rows of their places, and the cursor keeps its row on the screen: no
/// map from a row to the text and back, which is not the same on each row of a table (DOC-4,
/// D22-2). Their place in the text is the one of the new rows.
pub(super) fn keep_read_places(
    app: &mut App,
    cmds: &mut Commands,
    pass: Pass,
    (row, cursor, anchor): ReadPlaces,
    (shown, head): (&editor::Geometry, usize),
) {
    let Some(kept) = app.docs.writer().seen(pass).document().map(|d| d.kept()) else {
        return;
    };
    let Some(now) = kept.row_of_place(cursor).map(|r| head + r) else {
        return;
    };
    let anchor = anchor.and_then(|a| kept.row_of_place(a)).map(|r| head + r);
    let scroll = (app.docs.writer().seen(pass).reader().scroll() + now).saturating_sub(row);
    super::reader(
        app,
        pass,
        read::Msg::RowsMoved {
            scroll,
            row: now,
            anchor,
        },
    );
    if let Some(at) = app
        .docs
        .writer()
        .seen(pass)
        .reader()
        .at()
        .filter(|at| at.key != shown.key)
    {
        let at = TextPlace {
            key: shown.key,
            ..at.clone()
        };
        files_apply::docs_msg(
            app,
            cmds,
            docs::Msg::Reader(super::of_pass(pass, read::Msg::Remember(at))),
        );
    }
}
