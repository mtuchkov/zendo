//! The geometry of the dialog without a draw (LAYOUT-1): a frame in the middle of the screen,
//! and the veil over the rest.

use ratatui::layout::{Constraint, Flex, Layout as Split, Margin, Rect, Size};

const DIALOG: Size = Size::new(56, 9);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Areas {
    /// The whole screen: the background of a modal overlay (MOUSE-5).
    pub veil: Rect,
    pub frame: Rect,
    pub text: Rect,
    pub keep: Rect,
    pub take: Rect,
    pub error: Rect,
}

pub fn areas(screen: Rect) -> Areas {
    let [row] = Split::vertical([Constraint::Length(DIALOG.height)])
        .flex(Flex::Center)
        .areas(screen);
    let [frame] = Split::horizontal([Constraint::Length(DIALOG.width)])
        .flex(Flex::Center)
        .areas(row);
    let inner = frame.inner(Margin::new(1, 1));
    let rows = |row: u16, height: u16| {
        Rect::new(inner.x, inner.y + row, inner.width, height).intersection(inner)
    };
    // A failure names its file and the next step, so it gets two lines (FAIL-6).
    Areas {
        veil: screen,
        frame,
        text: rows(0, 2),
        keep: rows(3, 1),
        take: rows(4, 1),
        error: rows(5, 2),
    }
}
