//! Jumps inside a document (docs/zendo/panes/jumps.md): a link to a place of the open document
//! moves the cursor there in the same tab, and a back button at the line where it landed leads back.
use super::note_tabs::{tabs, tabs_mut};
use super::*;
use crate::setup::doc_tabs::Jump;
use crate::setup::state::LastDoc;

/// The key of the document that the note pane shows.
fn open_key(app: &App) -> Option<String> {
    app.docs.files().current().map(|c| crate::core::app::version::doc_key(app, c))
}

/// The note pane shows the document `p`, in any version.
pub(crate) fn shows(app: &App, p: &Path) -> bool {
    open_key(app).is_some_and(|key| key == crate::core::app::version::doc_key(app, p))
}

/// A link to the line `line`, from 1, of the open document: the cursor goes there, and the place
/// before is the way back (JUMP-1, JUMP-4).
pub(super) fn jump_in_doc(app: &mut App, cmds: &mut Commands, line: u32) {
    let Some(path) = open_key(app) else { return };
    let view = app.docs.writer().view();
    let back = LastDoc { path, scroll: view.scroll(), row: view.row(), col: view.col(), text: None };
    let lines = crate::core::app::fit::shown(app).rows.len().max(1) as u32;
    crate::core::app::files::when_open(app, cmds, Place::Line(line.saturating_sub(1) as usize));
    app.focus = Focus::Note;
    // A line past the end jumped to the last line: the button stands there.
    tabs_mut(app).push_jump(Jump { back, line: line.min(lines) });
}

/// The last jump inside the open document: its back button shows (JUMP-1).
pub fn last_jump(app: &App) -> Option<&Jump> {
    tabs(app)?.last_jump(&open_key(app)?)
}

/// The action `read.jump_back` or a click on the back button: back to the place of the last
/// jump (JUMP-2). False when the document has no jump.
pub(crate) fn jump_back(app: &mut App, cmds: &mut Commands) -> bool {
    let Some(jump) = open_key(app).and_then(|key| tabs_mut(app).pop_jump(&key)) else { return false };
    let (scroll, row, col) = (jump.back.scroll, jump.back.row, jump.back.col);
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::editor::read::Msg::SetPlace { scroll, row, col }));
    true
}

/// A press on the back button (JUMP-2). True when it hit the button. The float over the screen
/// takes the press.
pub(crate) fn click_back(app: &mut App, cmds: &mut Commands, p: &Pointed) -> bool {
    let on = p.on(&Target::JumpBack) && crate::core::app::info::reads(app) && app.docs.writer().float().is_none();
    on && jump_back(app, cmds)
}
