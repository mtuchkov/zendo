//! The test hooks of the core for the unit tests of the runtime above it (ADR 0049, Tests): what
//! only a test reads of a part of the model, how it builds one, and a step that no message takes.
//! Only the tests build them; from step C5 they are behind the feature `testing` of the core crate,
//! which only a dev-dependency turns on.
use super::{App, At, Cmd, Commands, Pass, files_apply, fit, library, step};
use crate::core::docs::large::{Large, LargeDocs};
use crate::core::shared::note::Note;
use crate::core::ui::WritePlan;
use std::path::Path;

/// The large documents whose views open with windows of the margin `margin`: the tests keep their
/// windows small.
pub fn large_docs(margin: usize) -> LargeDocs {
    LargeDocs::with_margin(margin)
}

/// The owner of the document `doc` of `docs`.
pub fn large(docs: &LargeDocs, doc: u64) -> Option<&Large> {
    docs.get(doc)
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
