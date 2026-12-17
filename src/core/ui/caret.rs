//! The look of the terminal cursor: its shape, and its color in the float (FLOAT-16). The runtime
//! writes it to the terminal when it changes.
use crate::core::app;
use crate::core::app::query;
use crate::core::app::{App, info, input};
use crate::core::ui::theme::CARET;
use ratatui::style::Color;

/// The shape and the color of the cursor. No color: the color of the terminal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Caret {
    pub block: bool,
    pub color: Option<Color>,
}

/// The cursor for the pane with the keys and the float (FLOAT-16).
pub fn caret(app: &App) -> Caret {
    use crate::keys::Pane;
    let read = input::key_pane(app) == Pane::Read && info::reads(app, app::Pass::Front);
    look(read, query::docs(app).writer().float().is_some())
}

/// A blinking block on the char in read mode and in the float; a blinking bar where you type. In
/// the float the block has the caret color (FLOAT-16).
fn look(read: bool, float: bool) -> Caret {
    Caret {
        block: read || float,
        color: float.then_some(CARET),
    }
}

#[cfg(test)]
#[path = "caret_tests.rs"]
mod tests;
