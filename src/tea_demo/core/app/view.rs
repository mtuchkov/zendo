//! The screen as a function of the model (chapter 5 of the zendo book). The root only puts the
//! layers of the layout in order, from the bottom up: the board, the status row, then one layer
//! for each overlay (OVERLAY-2, LAYOUT-5). Each component draws itself, with its own messages,
//! into the areas it gets; the root adds its address and gives it what it cannot know.

use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect, Size};
use ratatui::style::Stylize;
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, Widget};

use super::keys::hint;
use super::layout::{Layer, Layout, layout};
use super::{Model, Msg, Overlay};
use crate::tea_demo::core::keymap::{Action, Panel};
use crate::tea_demo::core::status_bar::{self, SaveState};
use crate::tea_demo::core::store::State;
use crate::tea_demo::core::ui::Ui;
use crate::tea_demo::core::{board, conflict_dialog};

pub fn view(model: &Model) -> Ui<Msg> {
    let mut ui = Ui::new(Rect::from((Position::ORIGIN, model.size)));
    match layout(model) {
        Layout::TooSmall { needed, notice, .. } => {
            draw_notice(model.size, needed, notice, &mut ui.buffer)
        }
        Layout::Fits {
            board: areas,
            status,
            overlays,
        } => {
            ui.child(Msg::Board, |ui| board::view(&model.board, &areas, ui));
            ui.child(Msg::Status, |ui| {
                status_bar::view(&model.status, &status_line(model), status, ui)
            });
            for (layer, overlay) in overlays.iter().zip(&model.overlays) {
                match (layer, overlay) {
                    (Layer::Conflict(areas), Overlay::Conflict(dialog)) => {
                        ui.child(Msg::Dialog, |ui| {
                            conflict_dialog::view(dialog, areas, &dialog_labels(model), ui)
                        });
                    }
                }
            }
        }
    }
    ui
}

/// The line under the notices: the state of the save from the store, the seed from the board,
/// the keys from the keymap, the name of the backup from the config.
fn status_line(model: &Model) -> status_bar::Line<'_> {
    let save = match model.store.state() {
        State::Loading => SaveState::Loading,
        State::Invalid => SaveState::Invalid,
        State::Blocked => SaveState::Blocked,
        State::Unread => SaveState::Unread,
        State::Failed => SaveState::Unsaved,
        State::Conflict { .. } => SaveState::Conflict,
        State::Ready if model.store.is_saving() => SaveState::Saving,
        State::Ready => SaveState::Saved,
    };
    status_bar::Line {
        save,
        seeding: model.board.is_seeding(),
        seed: model.board.seed(),
        new_seed_key: hint(model, Panel::Board, Action::NewSeed),
        quit_key: hint(model, Panel::Board, Action::Quit),
        backup: &model.backup,
    }
}

fn dialog_labels(model: &Model) -> conflict_dialog::Labels<'_> {
    conflict_dialog::Labels {
        keep_key: hint(model, Panel::Conflict, Action::KeepMine),
        take_key: hint(model, Panel::Conflict, Action::TakeDisk),
        backup: &model.backup,
    }
}

/// The only layer while the screen is too small (TEA-6). It belongs to no component: it is a
/// result of the layout.
fn draw_notice(size: Size, needed: Size, area: Rect, buffer: &mut Buffer) {
    let text = vec![
        Line::from("screen is too small".bold()),
        Line::from(format!(
            "{} × {} now, the demo needs {} × {}",
            size.width, size.height, needed.width, needed.height
        )),
    ];
    Paragraph::new(text).centered().render(area, buffer);
}

#[cfg(test)]
#[path = "view_tests.rs"]
mod tests;
