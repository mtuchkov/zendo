//! A key becomes an action of the keymap of the active panel, and the action becomes a message
//! (chapter 9 of the zendo book; KEYMAP-1, KEYMAP-2). The components get messages and hints as
//! text: none of them knows a key.

use ratatui::crossterm::event::KeyEvent;

use super::layout::{Layout, layout};
use super::{Cmd, Model, Msg, Overlay, update};
use crate::tea_demo::core::board;
use crate::tea_demo::core::conflict_dialog::{self, Choice};
use crate::tea_demo::core::keymap::{Action, Panel};

/// The panel that gets the keys now (ACTIVE-1, OVERLAY-2).
pub(super) fn active(model: &Model) -> Panel {
    match (layout(model), model.overlays.last()) {
        (Layout::TooSmall { .. }, _) => Panel::Notice,
        (Layout::Fits { .. }, Some(Overlay::Conflict(_))) => Panel::Conflict,
        (Layout::Fits { .. }, None) => Panel::Board,
    }
}

/// A key without an action changes nothing (KEYMAP-6).
pub(super) fn key(model: &mut Model, key: &KeyEvent) -> Vec<Cmd> {
    let Some(action) = model.keymap.action(active(model), key) else {
        return Vec::new();
    };
    let msg = match action {
        Action::Quit => Msg::Quit,
        Action::NewSeed => Msg::Board(board::Msg::NewSeed),
        Action::KeepMine => Msg::Dialog(conflict_dialog::Msg::Choose(Choice::KeepMine)),
        Action::TakeDisk => Msg::Dialog(conflict_dialog::Msg::Choose(Choice::TakeDisk)),
    };
    update(model, msg)
}

/// The name of the key of `action` in `panel`, for a hint of a view (KEYMAP-5).
pub(super) fn hint(model: &Model, panel: Panel, action: Action) -> Option<&str> {
    model.keymap.hint(panel, action)
}

#[cfg(test)]
#[path = "keys_tests.rs"]
mod tests;
