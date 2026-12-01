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
    /// The text of the new note, and its view.
    pub(super) draft: Draft,
    pub(super) view: Reader,
}

impl Float {
    /// A float with a new note, opened at `opened`: an empty title line, the cursor on the first
    /// line of the body (FLOAT-17).
    pub(crate) fn new(opened: chrono::DateTime<Local>) -> Self {
        let (draft, view) = (Draft::new_note(), Reader::default());
        Self { opened, rect: Rect::default(), draft, view }
    }
}

impl App {
    /// `alt-n`, `n`: a new note in a float over the screen; the open file in write mode is saved
    /// first (FLOAT-1, FLOAT-4, FLOAT-5). Nothing while a float is open (FLOAT-11).
    pub fn open_float(&mut self) {
        if self.docs.writer.float().is_some() {
            return;
        }
        if self.docs.writer.mode() == Mode::Write {
            self.save();
        }
        self.docs_msg(crate::core::docs::Msg::Editor(crate::core::editor::Msg::OpenFloat(self.now.local)));
    }

    /// `esc`: save the note, ask the name model for its title, and give back the screen as it was.
    /// A note without text makes no file (FLOAT-3, FLOAT-12, FLOAT-13, FLOAT-19).
    pub fn close_float(&mut self) {
        self.save();
        let made = self.docs.writer.path().cloned();
        if let Some(p) = &made {
            crate::agent::work::title_on_close(self, p.clone());
        }
        if self.docs.writer.float().is_none() {
            return;
        }
        self.docs_msg(crate::core::docs::Msg::Editor(crate::core::editor::Msg::CloseFloat));
        // A place to open that came while the float had the view (FLOAT-3).
        self.place_when_open();
        // The new note is a recent file (FIND-6).
        if let Some(p) = made {
            self.add_recent(&p);
        }
    }

    /// A key in the float: the keys of write mode; the keys that open a pane or move the focus do
    /// nothing (FLOAT-10).
    pub(crate) fn key_float(&mut self, k: KeyEvent) {
        use crate::keys::{GlobalAct, WriteAct};
        let global = self.keys.get::<crate::keys::GlobalAct>(&k);
        if global == Some(GlobalAct::Help) {
            self.did(Pane::Global, "help");
            return self.open_help(Pane::Write);
        }
        if crate::app::date_keys::date_key(self, Pane::Write, &k) || self.selection_key(Pane::Write, &k) {
            return;
        }
        let local = self.keys.get::<crate::keys::WriteAct>(&k);
        // The keys that open a pane or move the focus do nothing in the float (FLOAT-10).
        let inert = |a: &WriteAct| matches!(a, WriteAct::Chat | WriteAct::Delta | WriteAct::ToggleTree | WriteAct::AddToChat);
        self.did_some(Pane::Write, local.filter(|a| !inert(a)).map(WriteAct::name));
        match (local, global) {
            (Some(WriteAct::Done), _) => self.close_float(),
            (Some(a), _) if inert(&a) => {}
            (Some(_), _) | (None, None) => self.key_write(k, local),
            (None, Some(GlobalAct::Quit)) => {
                self.close_float();
                self.global_key(GlobalAct::Quit, Pane::Write);
            }
            // The global keys that open no pane and move no focus work (KEYMAP-3, FLOAT-10).
            (None, Some(a @ (GlobalAct::Wider | GlobalAct::Narrower | GlobalAct::Music))) => {
                self.global_key(a, Pane::Write);
            }
            (None, Some(_)) => {}
        }
    }
}


