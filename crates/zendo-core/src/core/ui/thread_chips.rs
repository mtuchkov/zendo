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
    /// The text around the chips.
    Text,
    /// The chip at the place that the caller names: the accent.
    Hot,
    /// A chip of the kind `k`, in the order of the inks of a chip: 0 a selection or a file, 1 text
    /// from the chat, 2 a chip whose file is gone.
    Chip(usize),
}

/// The parts of the chars `start..end` of `line`, a row of the wrap: the chip at `hot`, in chars
/// of the line, is hot, and the chips with a label in `gone` are of the kind of a chip whose file
/// is gone. A chip that the wrap cuts keeps its kind in the part on each row (CLAUDE-70); the two
/// marks of a chip show as spaces.
fn chip_parts(
    line: &str,
    (start, end): (usize, usize),
    hot: Option<(usize, usize)>,
    gone: &[String],
) -> Vec<(String, ChipPart)> {
    let chars: Vec<char> = line.chars().collect();
    let end = end.min(chars.len());
    // The chars `from..to` of the chip `a..b`: its two marks show as spaces, and an escaped mark
    // in its label stays text (CLAUDE-61).
    let shown = |(a, b): (usize, usize), (from, to): (usize, usize)| -> String {
        (from..to)
            .map(|i| if i == a || i + 1 == b { ' ' } else { chars[i] })
            .collect()
    };
    let kind = |(a, b): (usize, usize)| {
        let label: String = chars[a + 1..b - 1].iter().collect();
        match hot {
            Some(h) if h == (a, b) => ChipPart::Hot,
            _ if gone.iter().any(|g| *g == format!("{OPEN}{label}{CLOSE}")) => ChipPart::Chip(2),
            _ if label.starts_with(CHAT_MARK) => ChipPart::Chip(1),
            _ => ChipPart::Chip(0),
        }
    };
    let mut out = Vec::new();
    let mut at = start;
    for (a, b) in chip_ranges(line)
        .into_iter()
        .filter(|&(a, b)| a < end && start < b)
    {
        let (from, to) = (a.max(start), b.min(end));
        if from > at {
            out.push((chars[at..from].iter().collect(), ChipPart::Text));
        }
        out.push((shown((a, b), (from, to)), kind((a, b))));
        at = to;
    }
    if end > at {
        out.push((chars[at..end].iter().collect(), ChipPart::Text));
    }
    out
}

#[cfg(test)]
#[path = "thread_chips_tests.rs"]
mod tests;
