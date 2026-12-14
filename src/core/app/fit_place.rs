//! The read cursor as a place in the text (DOC-4): the fit puts the cursor and the selection back
//! on their places when the rows of the document are new.
use super::{App, Commands, Pass};

/// The read cursor is a place in the text (DOC-4): new rows of the same document, of another
/// width or text, put the cursor and the selection back on their places; a message of the reader
/// that moved the cursor in the update forgets its place, and the place follows the cursor.
pub(super) fn keep_text_place(app: &mut App, cmds: &mut Commands, pass: Pass, shown: &crate::core::editor::Geometry) {
    let Some(note) = crate::core::app::info::note(app) else { return };
    let doc = note.path.clone();
    // The lines as they are: no list of them is made for a key (BUDGET-1).
    let lines = crate::core::ui::doc_lines(app, pass, note);
    let src: &[String] = &lines;
    let view = app.docs.writer().seen(pass).view();
    // A render of a window that left the rows of the cursor and of the other end as they were
    // keeps their places: the map from a row to the text and back is not the same on each row.
    let above = |row: usize| shown.kept.is_some_and(|(key, from)| view.at().is_some_and(|at| at.key == key) && row < from);
    let kept = above(view.cursor().0) && view.anchor().is_none_or(|a| above(a.0));
    let (msgs, at) = match view.at().filter(|at| at.doc == doc && at.key != shown.key) {
        Some(at) if kept => (vec![], crate::core::editor::TextPlace { key: shown.key, ..at.clone() }),
        Some(at) => put_back(shown, src, at, (view.cursor(), view.anchor())),
        None => (vec![], place_of(shown, src, doc, (view.cursor(), view.anchor()))),
    };
    let msgs = msgs.into_iter().chain((view.at() != Some(&at)).then_some(crate::core::editor::read::Msg::Remember(at)));
    for msg in msgs.collect::<Vec<_>>() {
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(super::of_pass(pass, msg)));
    }
}

/// The cursor and the other end on the new rows, each on its place in the text with its
/// decoration; on the head they keep their rows.
fn put_back(shown: &crate::core::editor::Geometry, src: &[String], at: &crate::core::editor::TextPlace, now: (crate::core::editor::Pos, Option<crate::core::editor::Pos>)) -> (Vec<crate::core::editor::read::Msg>, crate::core::editor::TextPlace) {
    let back = |p, lead| decorated(shown, crate::core::app::cursor_map::source_to_shown_in(&shown.text, &shown.rows, (&shown.code, &shown.note), src, p), lead);
    let cursor = if at.in_head.0 { now.0 } else { back(at.cursor, at.lead.0) };
    let anchor = if at.in_head.1 { now.1 } else { at.anchor.map(|a| back(a, at.lead.1)) };
    (vec![crate::core::editor::read::Msg::PutBack { cursor, anchor }], crate::core::editor::TextPlace { key: shown.key, ..at.clone() })
}

/// The place `(row, col)` moved back over `lead` chars of decoration, as far as the row has only
/// decoration before it.
fn decorated(shown: &crate::core::editor::Geometry, (row, col): crate::core::editor::Pos, lead: usize) -> crate::core::editor::Pos {
    let text = shown.text.get(row).map_or("", String::as_str);
    let before = text.chars().take(col).collect::<Vec<_>>();
    let decoration = before.iter().rev().take_while(|c| !c.is_alphanumeric()).count();
    let only = decoration == before.len();
    (row, if only { col - lead.min(decoration) } else { col })
}

/// The place in the text of the cursor and of the other end, from the rows.
fn place_of(shown: &crate::core::editor::Geometry, src: &[String], doc: std::path::PathBuf, (cursor, anchor): (crate::core::editor::Pos, Option<crate::core::editor::Pos>)) -> crate::core::editor::TextPlace {
    use crate::core::app::cursor_map::{shown_to_source_in, source_to_shown_in};
    let to_text = |p| shown_to_source_in(&shown.text, &shown.rows, (&shown.code, &shown.note), src, p);
    // A place before the text of its row, on a bullet or a quote bar, keeps the chars between.
    let lead = |p: crate::core::editor::Pos, text| {
        let back = source_to_shown_in(&shown.text, &shown.rows, (&shown.code, &shown.note), src, text);
        if back.0 == p.0 { back.1.saturating_sub(p.1) } else { 0 }
    };
    let (text, anchor_text) = (to_text(cursor), anchor.map(to_text));
    let lead = (lead(cursor, text), anchor.zip(anchor_text).map_or(0, |(a, t)| lead(a, t)));
    let in_head = (cursor.0 < shown.head, anchor.is_some_and(|a| a.0 < shown.head));
    crate::core::editor::TextPlace { doc, key: shown.key, cursor: text, anchor: anchor_text, in_head, lead }
}
