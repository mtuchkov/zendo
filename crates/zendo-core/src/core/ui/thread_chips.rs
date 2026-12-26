//! The chips in the messages of the user in the chat and in the chat input with no theme: the
//! parts of a line with its chips, and the kind of each (CLAUDE-46, CLAUDE-62 to CLAUDE-64,
//! MODEL-7). The child `themed` styles them.
mod themed;
pub use themed::{chip_spans_at, chip_styles};

use crate::core::app::CHAT_MARK;
use crate::core::app::chips::{CLOSE, OPEN, chip_ranges};

/// The kind of a part of a line with chips.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChipPart {
    /// The text around the chips, also a chip that the wrap cuts.
    Text,
    /// The chip at the place that the caller names: the accent.
    Hot,
    /// A chip of the kind `k`, in the order of the inks of a chip: 0 a selection or a file, 1 text
    /// from the chat, 2 a chip whose file is gone.
    Chip(usize),
}

/// The parts of a piece of a line that starts at char `offset`: the chip at `hot` is hot, and
/// the chips with a label in `gone` are of the kind of a chip whose file is gone.
fn chip_parts(
    text: &str,
    offset: usize,
    hot: Option<(usize, usize)>,
    gone: &[String],
) -> Vec<(String, ChipPart)> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut at = 0;
    for (a, b) in chip_ranges(text) {
        if a > at {
            out.push((chars[at..a].iter().collect::<String>(), ChipPart::Text));
        }
        let label: String = chars[a + 1..b - 1].iter().collect();
        let part = match hot {
            Some(h) if h == (a + offset, b + offset) => ChipPart::Hot,
            _ if gone.iter().any(|g| *g == format!("{OPEN}{label}{CLOSE}")) => ChipPart::Chip(2),
            _ if label.starts_with(CHAT_MARK) => ChipPart::Chip(1),
            _ => ChipPart::Chip(0),
        };
        out.push((format!(" {label} "), part));
        at = b;
    }
    // A chip cut by the wrap: its marks show as spaces.
    let rest: String = chars[at..]
        .iter()
        .map(|c| if *c == OPEN || *c == CLOSE { ' ' } else { *c })
        .collect();
    if !rest.is_empty() {
        out.push((rest, ChipPart::Text));
    }
    out
}

#[cfg(test)]
#[path = "thread_chips_tests.rs"]
mod tests;
