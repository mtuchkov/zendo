//! A tile on the screen: its area, its border with its number, and its click.

use ratatui::style::{Color, Style};
use ratatui::widgets::{Block, BorderType, Clear, Widget};

use super::{HUES, Msg, Tile};
use crate::tea_demo::core::ui::Ui;

const PALETTE: [Color; HUES as usize] = [
    Color::Rgb(0xd0, 0x87, 0x70),
    Color::Rgb(0xeb, 0xcb, 0x8b),
    Color::Rgb(0xa3, 0xbe, 0x8c),
    Color::Rgb(0x8f, 0xbc, 0xbb),
    Color::Rgb(0x81, 0xa1, 0xc1),
    Color::Rgb(0xb4, 0x8e, 0xad),
    Color::Rgb(0xbf, 0x61, 0x6a),
    Color::Rgb(0xd8, 0xde, 0xe9),
];
const INK: Color = Color::Rgb(0x2e, 0x34, 0x40);

pub fn view(tile: &Tile, ui: &mut Ui<Msg>) {
    // VIEW-12: a block draws only its border and its style; the symbols under it stay without `Clear`.
    Clear.render(tile.area, &mut ui.buffer);
    Block::bordered()
        .border_type(BorderType::Rounded)
        .style(Style::new().bg(PALETTE[usize::from(tile.hue.0)]).fg(INK))
        .title(format!(" {} ", tile.id.0 + 1))
        .render(tile.area, &mut ui.buffer);
    ui.on_click(tile.area, |at| Msg::Clicked { at });
}
