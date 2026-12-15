//! The dialog on the screen, in the areas of its layout. It is modal: its veil covers the whole
//! screen, so the frame shows that the layers under it take no click, and a click on the veil is
//! a message of the dialog (MOUSE-5, VIEW-12).

use ratatui::layout::Rect;
use ratatui::style::{Color, Style, Stylize};
use ratatui::text::Line;
use ratatui::widgets::{Block, Clear, Paragraph, Widget, Wrap};

use super::layout::Areas;
use super::{Choice, ConflictDialog, Disk, Msg, Phase};
use crate::tea_demo::core::ui::Ui;

/// The style of each cell under the dialog: what is there stays readable and loses its colors.
const VEIL: Style = Style::new().fg(Color::DarkGray).bg(Color::Black);

/// The texts that the dialog does not know itself: the parent takes the names of the keys from
/// the keymap, and the name of the backup from the config (KEYMAP-5).
pub struct Labels<'a> {
    pub keep_key: Option<&'a str>,
    pub take_key: Option<&'a str>,
    pub backup: &'a str,
}

pub fn view(dialog: &ConflictDialog, areas: &Areas, labels: &Labels, ui: &mut Ui<Msg>) {
    veil(areas.veil, ui);
    Clear.render(areas.frame, &mut ui.buffer);
    Block::bordered()
        .title(" the state file changed outside ")
        .render(areas.frame, &mut ui.buffer);
    let text = vec![
        Line::from(format!("The demo keeps its version in {}.", labels.backup)),
        Line::from("Which version stays?"),
    ];
    Paragraph::new(text).render(areas.text, &mut ui.buffer);

    let disk_note = if dialog.disk == Disk::Gone {
        "no file"
    } else {
        "not valid"
    };
    let keep = choice(
        areas.keep,
        labels.keep_key,
        "keep mine",
        dialog.offers(Choice::KeepMine),
        "not valid",
        ui,
    );
    let take = choice(
        areas.take,
        labels.take_key,
        "take disk",
        dialog.offers(Choice::TakeDisk),
        disk_note,
        ui,
    );
    if keep {
        ui.on_click(areas.keep, |_| Msg::Choose(Choice::KeepMine));
    }
    if take {
        ui.on_click(areas.take, |_| Msg::Choose(Choice::TakeDisk));
    }
    if let Phase::Failed(error) = &dialog.phase {
        Paragraph::new(error.as_str().red())
            .wrap(Wrap { trim: true })
            .render(areas.error, &mut ui.buffer);
    }
}

/// The background of a modal overlay writes each cell of the screen and takes each click.
fn veil(area: Rect, ui: &mut Ui<Msg>) {
    ui.buffer.set_style(area, VEIL);
    ui.on_click(area, |_| Msg::ClickedOutside);
}

/// One line of a choice, with its key when the keymap has one. True when the user can take it.
fn choice(
    area: Rect,
    key: Option<&str>,
    name: &str,
    available: bool,
    why_not: &str,
    ui: &mut Ui<Msg>,
) -> bool {
    let label = key.map_or_else(|| name.to_owned(), |key| format!("[{key}] {name}"));
    let line = if available {
        Line::from(label.bold())
    } else {
        Line::from(format!("{label} ({why_not})").dark_gray())
    };
    line.render(area, &mut ui.buffer);
    available
}
