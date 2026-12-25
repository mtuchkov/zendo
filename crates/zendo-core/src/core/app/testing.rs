//! The test hooks of the core for the unit tests of the runtime above it (ADR 0049, Tests): what
//! only a test reads of a part of the model, how it builds one, and a step that no message takes.
//! Only the tests build them; from step C5 they are behind the feature `testing` of the core crate,
//! which only a dev-dependency turns on.
use super::{App, At, Cmd, Commands, Pass, files_apply, fit, library, step};
use crate::core::docs::{self, Docs};
use crate::core::docs::{Large, LargeDocs, LargeView as View};
use crate::core::shared::FileOp;
use crate::core::shared::note::Note;
use crate::core::ui::WritePlan;
use std::path::{Path, PathBuf};

/// The large documents whose views open with windows of the margin `margin`: the tests keep their
/// windows small.
pub fn large_docs(margin: usize) -> LargeDocs {
    LargeDocs::with_margin(margin)
}

/// The owner of the document `doc` of `docs`.
pub fn large(docs: &LargeDocs, doc: u64) -> Option<&Large> {
    docs.get(doc)
}

/// The large documents of `docs`, which a test reads after a read or a save.
pub fn large_docs_of(docs: &Docs) -> &LargeDocs {
    docs.large()
}

/// The read view of the large document that the note pane of `docs` shows, while it is the
/// current document.
pub fn large_view(docs: &Docs) -> Option<&View> {
    docs.large_view()
}

/// The notes of the library of `app`, which a test reads after the disk changed.
pub fn notes(app: &App) -> &[Note] {
    app.docs.files().notes()
}

/// Write mode of the editor as the screen of `app` has it now: its rows for the keys and the mouse.
pub fn written(app: &App, pass: Pass) -> WritePlan {
    fit::written(app, pass)
}

/// The move of `old` to `target` that the title of a closed float asks for (FLOAT-20), as a step
/// of a unit test of the runtime, which makes the commands of the move wait. No message asks for a
/// move: only the core chooses the paths of a move, so the program and the integration tests have
/// no such step. It should become a message.
pub fn move_as_title(app: &mut App, old: &Path, target: &Path, at: At) -> Vec<Cmd> {
    app.now = at;
    let mut cmds = Commands::default();
    library::today(app, &mut cmds);
    files_apply::move_file(app, &mut cmds, old, target);
    step::finish(app, cmds)
}

/// The write of `body` to the document `path`, as a save asks for it (WRITE-13), as a step of a
/// unit test of the runtime; `new` for the first save of a new note. Only the core decides what a
/// save writes (CORE-3), so no message of a test asks for a write.
pub fn write(app: &mut App, path: PathBuf, body: &str, new: bool, at: At) -> Vec<Cmd> {
    app.now = at;
    let mut cmds = Commands::default();
    library::today(app, &mut cmds);
    let body = body.into();
    files_apply::docs_msg(app, &mut cmds, docs::Msg::Write { path, body, new });
    step::finish(app, cmds)
}

/// The file operation `op` of the tree, as the tree asks for it after its question (decision D3
/// of #188), as a step of a unit test of the runtime with no question: the key of the tree renames
/// only a file (FILES-13), so no message asks for the rest.
pub fn tree_file(app: &mut App, op: FileOp, at: At) -> Vec<Cmd> {
    app.now = at;
    let mut cmds = Commands::default();
    library::today(app, &mut cmds);
    files_apply::file_op(app, &mut cmds, op);
    step::finish(app, cmds)
}
