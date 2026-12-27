//! The escape sequences of the look of the terminal cursor, which the program decides (FLOAT-16).
use crate::runtime::platform::program::Cursor;
use ratatui::style::Color;

/// The escape sequences that give the cursor its look: DECSCUSR for the shape, OSC 12 for the
/// color and OSC 112 to give the terminal its own color back.
pub(super) fn seq(c: Cursor) -> String {
    let shape = if c.block { "\x1b[1 q" } else { "\x1b[5 q" };
    let color = match c.color {
        Some(Color::Rgb(r, g, b)) => format!("\x1b]12;#{r:02X}{g:02X}{b:02X}\x1b\\"),
        _ => "\x1b]112\x1b\\".to_string(),
    };
    format!("{shape}{color}")
}

/// The escape sequence that gives the terminal its own cursor color back.
pub(super) const RESET_COLOR: &str = "\x1b]112\x1b\\";

#[cfg(test)]
#[path = "terminal_caret_tests.rs"]
mod tests;
