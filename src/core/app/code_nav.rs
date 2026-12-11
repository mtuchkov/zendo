//! Code navigation in the note pane (docs/zendo/panes/code-navigation.md, ADR 0037): a ctrl-click
//! or an action of the keymap pane `code` asks the server of the file about the name at a place;
//! its answer opens the place, or a list of places, and `read.jump_back` leads back to the name.
//!
//! The pane `code` is a layer over `read` and `write` while the note pane shows a file whose server
//! runs (NAV-18): in read mode each of its keys comes first; in write mode only a key with `ctrl`
//! or `alt`, or a function key, so that a key that types stays a key of the text (Design).
use super::link_open::{NoLink, ask_link, reader_at};
use super::*;
use crate::core::lsp::{Shows, Want};
use crate::keys::{CodeAct, Pane};
use crate::lsp::client::{Answer, Kind, Place as Found};

#[path = "code_nav_model.rs"]
mod model;
pub use model::{List, Msg as NavMsg, Nav, Out as NavOut, Spot};
#[path = "code_nav_list.rs"]
mod places;
#[path = "code_hover.rs"]
pub mod hover;
pub(crate) use places::{key_places, mouse_places};

/// The note pane shows a file whose server runs, in read mode or in write mode, with no float
/// over it: the keys of `code` and a ctrl-click on a name ask the server (NAV-1, NAV-18).
pub fn applies(app: &App) -> bool {
    matches!(crate::core::app::input::key_pane(app), Pane::Read | Pane::Write) && served(app)
}

/// The document of the note pane is a file whose server runs: Ready or Reading (LSP-3, LSP-4).
fn served(app: &App) -> bool {
    let files = app.docs.files();
    let plain = app.docs.writer().float().is_none() && files.opening().is_none() && crate::core::app::read::large::lines(app).is_none() && !crate::core::app::write_large::writes(app);
    plain && files.current().is_some_and(|p| app.lsp.serves(p))
}

/// Write mode in a file whose server runs: a ctrl-click there opens a definition (NAV-1).
pub(crate) fn writes_code(app: &App) -> bool {
    app.docs.writer().mode() == Mode::Write && served(app)
}

/// Ask the server about the name at the char `column` of the line `line`, both from 0: the
/// request that waits ends first (NAV-7). While the server reads the code, the flash line says
/// that the place opens when it answers (NAV-4). False when no server runs for the file.
pub fn ask(app: &mut App, cmds: &mut Commands, kind: Kind, line: usize, column: usize) -> bool {
    cancel(app, cmds);
    if !crate::core::app::lsp::ask(app, cmds, kind, line, column) {
        return false;
    }
    let at = spot(app);
    app.nav.update(NavMsg::Ask(kind, at));
    if let Some(Shows::Reading { name, .. }) = crate::core::app::lsp::shows(app) {
        crate::core::app::info::flash(app, format!("{name} reads the code: the place opens when it answers · esc cancels"));
    }
    true
}

/// The request that waits ends with no place, and its server forgets it (NAV-7). True when one
/// waited.
pub(crate) fn cancel(app: &mut App, cmds: &mut Commands) -> bool {
    let waited = app.nav.update(NavMsg::Cancel) == NavOut::Cancelled(true);
    if waited {
        crate::core::app::lsp::cancel(app, cmds, Want::Places);
    }
    waited
}

/// Where the user is and what takes the keys now (NAV-7).
fn spot(app: &App) -> Spot {
    let (session, doc) = crate::core::app::link_open::here(app);
    let writer = app.docs.writer();
    let version = (writer.mode() == Mode::Write).then(|| writer.editor().version());
    Spot { session, doc, mode: writer.mode(), float: writer.float().is_some(), focus: app.focus, version }
}

/// Each step: a request that waits ends, and the list of places closes, when the user left the
/// document, the tab or the agent session, or the mode, the float or the focus changed: a late
/// place would end the writing of the user or take the keys of another pane (NAV-7).
pub(crate) fn follow(app: &mut App, cmds: &mut Commands) {
    let here = spot(app);
    if app.nav.update(NavMsg::Follow(here)) == NavOut::Cancelled(true) {
        crate::core::app::lsp::cancel(app, cmds, Want::Places);
    }
}

/// The answer of the latest request of the kind `want` came. A place opens; more places show in a
/// list (NAV-6); no place, or an error of the server, is said in the flash line (NAV-8). An answer
/// that comes after the user left is dropped quietly.
pub(crate) fn answered(app: &mut App, cmds: &mut Commands, want: Want) {
    if want == Want::Hover {
        return hover::answered(app);
    }
    let NavOut::Counts(Some(kind)) = app.nav.update(NavMsg::Answer(spot(app))) else { return };
    match crate::core::app::lsp::answer(app, want).cloned() {
        Some(Answer::Places(mut places)) if places.len() == 1 => open(app, cmds, places.remove(0)),
        Some(Answer::Places(places)) if places.is_empty() => crate::core::app::info::flash(app, no_place(kind)),
        Some(Answer::Places(places)) => drop(app.nav.update(NavMsg::Show(kind, places, spot(app)))),
        Some(Answer::Failed(why)) => crate::core::app::info::flash(app, format!("the language server could not answer: {why}")),
        _ => {}
    }
}

/// What the flash line says when the server knows no place (NAV-8).
fn no_place(kind: Kind) -> String {
    let what = match kind {
        Kind::Definition => "definition",
        Kind::TypeDefinition => "type definition",
        Kind::Implementation => "implementation",
        Kind::References => "use",
        Kind::Hover => "hover",
    };
    format!("the language server knows no {what} of the name under the cursor")
}

/// A place opens: in the open document it is a jump; another document opens in its tab, with the
/// cursor on the name; the way back leads to the place of the cursor now (NAV-2, NAV-3). Write
/// mode ends first, as for a link (TABS-11).
pub(crate) fn open(app: &mut App, cmds: &mut Commands, place: Found) {
    if app.docs.writer().mode() == Mode::Write {
        crate::core::app::files::finish_write(app, cmds);
    }
    let (line, column) = (place.line, place.column);
    if crate::core::app::jumps::shows(app, &place.path) {
        return crate::core::app::jumps::jump_to(app, cmds, Place::Name { line, column }, line as u32 + 1, column);
    }
    crate::core::app::jumps::open_name(app, cmds, place.path, line, column);
}

/// The layer `code` stands over the keys of `pane` now (NAV-18).
pub(crate) fn layer(app: &App, pane: Pane) -> bool {
    matches!(pane, Pane::Read | Pane::Write) && served(app)
}

/// A key for the pane `code`, before the keys of `pane`: `esc` cancels the request that waits
/// (NAV-7), an action asks the server (NAV-2). True when the key did something.
pub(crate) fn code_key(app: &mut App, cmds: &mut Commands, pane: Pane, k: &KeyEvent) -> bool {
    if !layer(app, pane) {
        return false;
    }
    if k.code == KeyCode::Esc && k.modifiers.is_empty() && cancel(app, cmds) {
        crate::core::app::info::flash(app, "code navigation: the request is cancelled");
        return true;
    }
    let Some(act) = app.keys.get::<CodeAct>(k).filter(|_| layer_takes(app, pane, k)) else { return false };
    run(app, cmds, pane, act);
    true
}

/// An action of the pane `code` in `pane`, read mode or write mode: it asks the server about the
/// name under the cursor (NAV-2), from a key or the end of a sequence (NAV-19).
pub(crate) fn run(app: &mut App, cmds: &mut Commands, pane: Pane, act: CodeAct) {
    crate::core::app::count::did(app, cmds, Pane::Code, act.name());
    let kind = match act {
        CodeAct::Definition => Kind::Definition,
        CodeAct::TypeDefinition => Kind::TypeDefinition,
        CodeAct::Implementations => Kind::Implementation,
        CodeAct::References => Kind::References,
        CodeAct::Hover => return hover::run(app, cmds, pane),
    };
    let at = if pane == Pane::Write { Some((app.docs.writer().editor().row, app.docs.writer().editor().col)) } else { reader_at(app).map(|(_, _, line, col)| (line, col)) };
    match at {
        Some((line, column)) => drop(ask(app, cmds, kind, line, column)),
        None => crate::core::app::info::flash(app, "code navigation: the place under the cursor is not known yet; try again"),
    }
}

/// The layer `code` takes the key `k` over the keys of `pane`: in read mode each key (NAV-18); in
/// write mode only a key with `ctrl` or `alt`, or a function key, that no action of `write`, of
/// `selection` or of `global` has: write mode keeps its keys, and typing stays (Design).
pub(crate) fn layer_takes(app: &App, pane: Pane, k: &KeyEvent) -> bool {
    let own = [Pane::Write, Pane::Selected, Pane::Global].iter().any(|p| app.keys.act(*p, k).is_some());
    pane == Pane::Read || !crate::keys::may_type(k) && !own
}

/// A ctrl-click in read mode on the cell `(x, y)` of the text, where the press put the read cursor:
/// a link opens (LINK-1, NAV-5); in a file whose server runs, where no link is and the pointer is
/// on a char of the row that is no space, the definition of the name (NAV-1).
pub(crate) fn click_read(app: &mut App, cmds: &mut Commands, x: u16, y: u16) -> bool {
    if !served(app) {
        return crate::core::app::link_open::open_link_at_reader(app, cmds, NoLink::Nothing);
    }
    let Some((path, text, line, column)) = reader_at(app) else { return false };
    let row = crate::core::app::fit::shown(app, Pass::Front).text.get(app.docs.writer().view().scroll() + usize::from(y)).cloned().unwrap_or_default();
    let on = crate::text::select::char_at(&row, usize::from(x)).and_then(|i| row.chars().nth(i)).is_some_and(|c| !c.is_whitespace());
    let or = if on { NoLink::Code { line, column } } else { NoLink::Nothing };
    ask_link(app, cmds, &[(text, column)], Some(&path), or) || on && ask(app, cmds, Kind::Definition, line, column)
}

/// A ctrl-click in write mode on the cell `(x, y)` of the text, in a file whose server runs, on a
/// char of the row that is no space: the editor cursor goes to the char under the pointer, and a
/// link there opens, else the definition of the name (NAV-1, NAV-5).
pub(crate) fn click_write(app: &mut App, cmds: &mut Commands, x: u16, y: u16) -> bool {
    let at = write_place(app, usize::from(x), usize::from(y)).filter(|_| writes_code(app));
    let Some((line, column)) = at else { return false };
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Cursor { row: line, col: column }));
    let (text, path) = (app.docs.writer().editor().lines.get(line).cloned().unwrap_or_default(), app.docs.writer().path().cloned());
    ask_link(app, cmds, &[(text, column)], path.as_deref(), NoLink::Code { line, column }) || ask(app, cmds, Kind::Definition, line, column)
}

/// The source line and char, from 0, of the char that is no space under the cell `(x, y)` of the
/// text of write mode, as the rows of write mode show them.
fn write_place(app: &App, x: usize, y: usize) -> Option<(usize, usize)> {
    let plan = crate::core::app::fit::written(app, Pass::Front);
    let row = app.docs.writer().view().scroll() + y;
    plan.shown.spans.iter().find(|s| s.row == row).and_then(|s| s.char_at(x))
}

/// The list of places over the note pane, while it shows (NAV-6).
pub fn list(app: &App) -> Option<&List> {
    app.nav.list()
}

#[cfg(test)]
#[path = "code_nav_tests.rs"]
mod tests;
