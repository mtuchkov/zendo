//! The cursor stays on the same char when the mode changes: the read cursor is a row and a char of
//! the formatted text, the write cursor a line and a char of the source.
//!
//! Where the map lives (#290): the editor keeps it, next to its rows (`editor::geometry`), and
//! answers by the key of the rows that the root makes from the theme, the head of the note and the
//! width (`fit::shown_key`), with the source lines that the root gives: the text of the library
//! while no editor holds the note (`ui::doc_lines`). The decision goes to the editor as its message
//! (`editor::Msg::Cursor`, `read::Msg::Place`).
use super::{App, Commands, Pass};
use crate::core::app::{files_apply, fit, info};
use crate::core::docs::editor;
use crate::core::docs::editor::read;
use crate::core::{docs, ui};

/// The source line and char, from 0, of the read cursor of the document that shows, in its text
/// as read mode shows it; none when no document shows.
pub fn read_cursor(app: &App) -> Option<(usize, usize)> {
    let note = info::note_facts(app)?;
    let src = ui::doc_lines(app, &note);
    let key = fit::shown_key(app, Pass::Front);
    Some(app.docs.read_to_source(key, &src, app.docs.read_cursor()))
}

/// Read → write: the editor cursor on the char of the read cursor.
/// The lines of the editor are read in place: no copy of the note (BUDGET-1).
pub(in crate::core) fn cursor_to_editor(app: &mut App, cmds: &mut Commands) {
    let key = fit::shown_key(app, Pass::Front);
    let (line, col) = app
        .docs
        .read_to_source(key, app.docs.edit_lines(), app.docs.read_cursor());
    files_apply::docs_msg(
        app,
        cmds,
        docs::Msg::Editor(editor::Msg::Cursor { row: line, col }),
    );
}

/// Write → read: the read cursor on the char of the editor cursor, in the text as it is now: the
/// rows are made first, then asked for by their key.
pub(in crate::core) fn cursor_to_read(app: &mut App, cmds: &mut Commands) {
    let key = fit::read_model(app, cmds);
    let Some(note) = info::note_facts(app) else {
        return;
    };
    let src = ui::doc_lines(app, &note);
    let (row, col) = app.docs.read_to_shown(key, &src, app.docs.edit_cursor());
    files_apply::docs_msg(app, cmds, docs::Msg::Reader(read::Msg::Place { row, col }));
}
