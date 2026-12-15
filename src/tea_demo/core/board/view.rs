//! The board on the screen: the background with the button, then the tiles from the bottom up.
//! Each tile draws itself with its own messages, and the board adds the name of the tile.

use ratatui::style::{Color, Style, Stylize};
use ratatui::text::Line;
use ratatui::widgets::{Block, Widget};

use super::layout::{Areas, BUTTON};
use super::{Board, Msg, tile};
use crate::tea_demo::core::ui::Ui;

const BACKGROUND: Color = Color::Rgb(0x2e, 0x34, 0x40);

pub fn view(board: &Board, areas: &Areas, ui: &mut Ui<Msg>) {
    Block::new()
        .style(Style::new().bg(BACKGROUND))
        .render(areas.field, &mut ui.buffer);
    Line::from(BUTTON.bold()).render(areas.button, &mut ui.buffer);
    ui.on_click(areas.button, |_| Msg::NewSeed);

    for tile in board.tiles().into_iter().flatten() {
        let id = tile.id();
        ui.child(move |msg| Msg::Tile { id, msg }, |ui| tile::view(tile, ui));
    }
}
