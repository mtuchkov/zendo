//! Jumps inside a document (docs/zendo/panes/jumps.md): a link to a place of the open document
//! moves the cursor there in the same tab, and a back button at the line where it landed leads back.
use super::note_tabs::{tabs, tabs_msg};
use super::*;
use crate::core::tabs::{Jump, Msg as TabsMsg, Out as TabsOut};
use crate::setup::state::LastDoc;

/// The key of the document that the note pane shows.
fn open_key(app: &App) -> Option<String> {
    app.docs.files().current().map(|c| crate::core::app::version::doc_key(app, c))
}

/// The note pane shows the document `p`, in any version.
pub(crate) fn shows(app: &App, p: &Path) -> bool {
    open_key(app).is_some_and(|key| key == crate::core::app::version::doc_key(app, p))
}

/// The place of the read cursor in the open document, as the way back keeps it.
fn back_here(app: &App) -> Option<LastDoc> {
    let path = open_key(app)?;
    let (view, open) = (app.docs.writer().view(), app.docs.files().current());
    // The way back is a place in the text: it leads to the same line at each width (DOC-4).
    let text = view.at().filter(|at| Some(&at.doc) == open && !at.in_head.0).map(|at| at.cursor);
    Some(LastDoc { path, scroll: view.scroll(), row: view.row(), col: view.col(), text })
}

/// A link to the line `line`, from 1, of the open document: the cursor goes there, and the place
/// before is the way back (JUMP-1, JUMP-4).
pub(super) fn jump_in_doc(app: &mut App, cmds: &mut Commands, line: u32) {
    jump_to(app, cmds, Place::LinkLine(line.saturating_sub(1) as usize), line);
}

/// A jump to `place` of the open document, on the line `line` from 1: the button stands there
/// (JUMP-1, NAV-2).
pub(super) fn jump_to(app: &mut App, cmds: &mut Commands, place: Place, line: u32) {
    let Some(back) = back_here(app) else { return };
    let lines = crate::core::app::fit::shown(app, Pass::Front).rows.len().max(1) as u32;
    crate::core::app::files::when_open(app, cmds, place);
    app.focus = Focus::Note;
    // A line past the end jumped to the last line: the button stands there.
    tabs_msg(app, cmds, TabsMsg::Jump(Jump { back, line: line.min(lines) }));
}

/// A place of a name in another document: it opens in its tab with the cursor on the name, and the
/// way back of that document leads to the place of the read cursor now (NAV-2, NAV-3).
pub(super) fn open_name(app: &mut App, cmds: &mut Commands, path: PathBuf, line: usize, column: usize) {
    let (back, doc) = (back_here(app), crate::core::app::version::doc_key(app, &path));
    crate::core::app::note_tabs::open_in_tab(app, cmds, path, None);
    crate::core::app::files::when_open(app, cmds, Place::Name { line, column });
    if let Some(back) = back {
        tabs_msg(app, cmds, TabsMsg::JumpTo { doc, jump: Jump { back, line: line as u32 + 1 } });
    }
}

/// The last jump inside the open document: its back button shows (JUMP-1).
pub fn last_jump(app: &App) -> Option<&Jump> {
    tabs(app)?.last_jump(&open_key(app)?)
}

/// The action `read.jump_back` or a click on the back button: back to the place of the last
/// jump (JUMP-2); from a definition in another document, its tab is active again (NAV-3). False
/// when the document has no jump.
pub(crate) fn jump_back(app: &mut App, cmds: &mut Commands) -> bool {
    let Some(key) = open_key(app) else { return false };
    let TabsOut::Back(jump) = tabs_msg(app, cmds, TabsMsg::Back(key.clone())) else { return false };
    let back = jump.back;
    if back.path != key {
        let path = crate::core::app::version::session_path(app, &app.cfg.root.join(&back.path));
        crate::core::app::note_tabs::open_in_tab(app, cmds, path, None);
    }
    crate::core::app::files::when_open(app, cmds, Place::At { scroll: back.scroll, row: back.row, col: back.col, text: back.text });
    true
}

/// A press on the back button (JUMP-2). True when it hit the button. The float over the screen
/// takes the press.
pub(crate) fn click_back(app: &mut App, cmds: &mut Commands, p: &Pointed) -> bool {
    let on = p.on(&Target::JumpBack) && crate::core::app::info::reads(app, Pass::Front) && app.docs.writer().float().is_none();
    on && jump_back(app, cmds)
}
