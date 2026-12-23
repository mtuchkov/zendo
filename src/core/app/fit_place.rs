//! The read cursor as a place in the text (DOC-4): the fit puts the cursor and the selection back
//! on their places when the rows of the document are new. The editor decides the messages of its
//! read view from its rows and the source lines that the root gives (#290).
use super::{App, Commands, Pass};
use crate::core::app::{files_apply, info};
use crate::core::editor::read;
use crate::core::{docs, ui};

/// The read cursor is a place in the text (DOC-4): new rows of the same document, of another
/// width or text, put the cursor and the selection back on their places; a message of the reader
/// that moved the cursor in the update forgets its place, and the place follows the cursor.
pub(super) fn keep_text_place(app: &mut App, cmds: &mut Commands, pass: Pass) {
    let msgs = {
        let Some(note) = info::note_facts(app) else {
            return;
        };
        // The lines as they are: no list of them is made for a key (BUDGET-1).
        let lines = ui::doc_lines(app, pass, &note);
        app.docs.text_place_in(pass, note.path, &lines)
    };
    send(app, cmds, pass, msgs);
}

/// The read cursor on its row of the view, and the places in the text of the cursor and of the
/// other end of the selection: rows of blocks that are current, under `head` rows of the head.
pub(super) type ReadPlaces = (usize, (usize, isize), Option<(usize, isize)>);

/// The places of the read cursor and of the other end of the selection, when both are on rows of
/// blocks that are current, which a render of other blocks keeps (D22-2).
pub(super) fn read_places(app: &App, pass: Pass, head: usize) -> Option<ReadPlaces> {
    app.docs.read_places_in(pass, head)
}

/// After a render of other blocks of the same text, the read cursor and the other end of the
/// selection go to the new rows of their places, and the cursor keeps its row on the screen: no
/// map from a row to the text and back, which is not the same on each row of a table (DOC-4,
/// D22-2). Their place in the text is the one of the new rows.
pub(super) fn keep_read_places(
    app: &mut App,
    cmds: &mut Commands,
    pass: Pass,
    places: ReadPlaces,
    head: usize,
) {
    let msgs = app.docs.read_places_moved_in(pass, places, head);
    send(app, cmds, pass, msgs);
}

/// The messages `msgs` for the read view of the pass.
fn send(app: &mut App, cmds: &mut Commands, pass: Pass, msgs: Vec<read::Msg>) {
    for msg in msgs {
        files_apply::docs_msg(app, cmds, docs::Msg::Reader(super::of_pass(pass, msg)));
    }
}
