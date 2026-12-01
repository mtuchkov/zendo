//! The new note in a float (FLOAT-1 to FLOAT-15): a second editor in write mode, with a draft and
//! a view of its own, that the writer makes active while the float is open, so every key of write
//! mode works as in the note pane (ACTIVE-2). The screen behind keeps its own state.
use super::*;
use crate::keys::Pane;

/// The new note in a float.
pub struct Float {
    /// When the user opened the float: the date under the title (FLOAT-7).
    pub opened: chrono::DateTime<Local>,
    /// The area of the float in the last frame, for the mouse.
    pub rect: Rect,
    /// The error that turned the notes off: the float shows it in place of the note and saves
    /// nothing (PROFILE-16).
    pub error: Option<String>,
    /// The text of the new note, and its view.
    pub(super) draft: Draft,
    pub(super) view: Reader,
}

impl Float {
    /// A float with a new note, opened at `opened`: an empty title line, the cursor on the first
    /// line of the body (FLOAT-17).
    pub(crate) fn new(opened: chrono::DateTime<Local>, error: Option<String>) -> Self {
        let (draft, view) = (Draft::new_note(), Reader::default());
        Self { opened, rect: Rect::default(), error, draft, view }
    }
}

/// `alt-n`, `n`: a new note in a float over the screen; the open file in write mode is saved
/// first (FLOAT-1, FLOAT-4, FLOAT-5). Nothing while a float is open (FLOAT-11).
pub fn open_float(app: &mut App, cmds: &mut Commands) {
    if app.docs.writer.float().is_some() {
        return;
    }
    if app.docs.writer.mode() == Mode::Write {
        crate::app::files::save(app, cmds);
    }
    crate::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::OpenFloat { at: app.now.local, error: app.cfg.notes_off.clone() }));
}

/// `esc`: save the note, ask the name model for its title, and give back the screen as it was.
/// A note without text makes no file (FLOAT-3, FLOAT-12, FLOAT-13, FLOAT-19).
pub fn close_float(app: &mut App, cmds: &mut Commands) {
    // PROFILE-16: with the notes off, the float saves no note.
    if notes_off(app) {
        crate::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::CloseFloat));
        return crate::app::files::place_when_open(app, cmds);
    }
    crate::app::files::save(app, cmds);
    let made = app.docs.writer.path().cloned();
    if let Some(p) = &made {
        crate::agent::work::title_on_close(app, cmds, p.clone());
    }
    if app.docs.writer.float().is_none() {
        return;
    }
    crate::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::CloseFloat));
    // A place to open that came while the float had the view (FLOAT-3).
    crate::app::files::place_when_open(app, cmds);
    // The new note is a recent file (FIND-6).
    if let Some(p) = made {
        crate::app::find::add_recent(app, cmds, &p);
    }
}

/// The float is open with the notes off: it shows their error and keeps no text (PROFILE-16).
pub(crate) fn notes_off(app: &App) -> bool {
    app.docs.writer.float().is_some_and(|f| f.error.is_some())
}

/// A key in the float: the keys of write mode; the keys that open a pane or move the focus do
/// nothing (FLOAT-10).
pub(crate) fn key_float(app: &mut App, cmds: &mut Commands, k: KeyEvent) {
    use crate::keys::{GlobalAct, WriteAct};
    let global = app.keys.get::<crate::keys::GlobalAct>(&k);
    if global == Some(GlobalAct::Help) {
        crate::app::count::did(app, cmds, Pane::Global, "help");
        return crate::app::input::open_help(app, Pane::Write);
    }
    if crate::app::date_keys::date_key(app, cmds, Pane::Write, &k) || crate::app::selection::selection_key(app, cmds, Pane::Write, &k) {
        return;
    }
    let local = app.keys.get::<crate::keys::WriteAct>(&k);
    // PROFILE-16: with the notes off, only the keys that close the float work.
    if notes_off(app) {
        return match (local, global) {
            (Some(WriteAct::Done), _) => close_float(app, cmds),
            (None, Some(GlobalAct::Quit)) => {
                close_float(app, cmds);
                crate::app::input::global_key(app, cmds, GlobalAct::Quit, Pane::Write);
            }
            _ => {}
        };
    }
    // The keys that open a pane or move the focus do nothing in the float (FLOAT-10).
    let inert = |a: &WriteAct| matches!(a, WriteAct::Chat | WriteAct::Delta | WriteAct::ToggleTree | WriteAct::AddToChat);
    crate::app::count::did_some(app, cmds, Pane::Write, local.filter(|a| !inert(a)).map(WriteAct::name));
    match (local, global) {
        (Some(WriteAct::Done), _) => close_float(app, cmds),
        (Some(a), _) if inert(&a) => {}
        (Some(_), _) | (None, None) => crate::app::write::key_write(app, cmds, k, local),
        (None, Some(GlobalAct::Quit)) => {
            close_float(app, cmds);
            crate::app::input::global_key(app, cmds, GlobalAct::Quit, Pane::Write);
        }
        // The global keys that open no pane and move no focus work (KEYMAP-3, FLOAT-10).
        (None, Some(a @ (GlobalAct::Wider | GlobalAct::Narrower | GlobalAct::Music))) => {
            crate::app::input::global_key(app, cmds, a, Pane::Write);
        }
        (None, Some(_)) => {}
    }
}


