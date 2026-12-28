//! The chips in the messages of the user in the chat and in the chat input in the colors of a
//! theme: the parts of the layout, which reads no theme (MODEL-7), styled.
use super::{ChipPart, chip_parts};
use crate::core::agent::lay::chip_inks;
use crate::core::shared::theme::Theme;
use ratatui::style::Style;
use ratatui::text::Span;

/// The styles of a chip in the theme `t`.
pub fn chip_styles(t: &Theme) -> [Style; 3] {
    chip_inks().map(|ink| ink.style(t))
}

/// The spans of the chars `shown` of `line`, a row of the wrap; the chip at `hot`, in chars of the
/// line, gets the accent, and the chips with a label in `gone` are red. A chip that the wrap cuts
/// keeps its color in each part (CLAUDE-70).
pub fn chip_spans_at(
    line: &str,
    shown: (usize, usize),
    base: Style,
    chip: [Style; 3],
    hot: Option<(usize, usize, Style)>,
    gone: &[String],
) -> Vec<Span<'static>> {
    let style = |part| match part {
        ChipPart::Text => base,
        ChipPart::Hot => hot.map_or(base, |(_, _, s)| s),
        ChipPart::Chip(k) => chip[k],
    };
    let parts = chip_parts(line, shown, hot.map(|(a, b, _)| (a, b)), gone);
    parts
        .into_iter()
        .map(|(s, part)| Span::styled(s, style(part)))
        .collect()
}
