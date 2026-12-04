//! The chips in the messages of the user in the chat and in the chat input: their spans, their
//! places in the wrapped rows, and their labels (CLAUDE-46, CLAUDE-62 to CLAUDE-64).
use super::*;
pub(crate) use crate::core::transcript::lay::chips::chip_inks;

/// A question with each chip as its label in marks, for one line of text.
pub(super) fn with_labels(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let (mut out, at) = crate::core::app::chips::chip_ranges(text).into_iter().fold((String::new(), 0), |(mut out, at), (a, b)| {
        out.extend(&chars[at..a]);
        out.push_str(&format!("[{}]", crate::core::app::chips::label_of(&chars[a + 1..b - 1].iter().collect::<String>())));
        (out, b)
    });
    out.extend(&chars[at..]);
    out
}

/// The styles of a chip in the theme `t`.
pub fn chip_styles(t: &Theme) -> [Style; 3] {
    chip_inks().map(|ink| ink.style(t))
}

/// The same for a piece of a line that starts at char `offset`; the chip at `hot` gets the accent,
/// and the chips with a label in `gone` are red.
pub fn chip_spans_at(text: &str, offset: usize, base: Style, chip: [Style; 3], hot: Option<(usize, usize, Style)>, gone: &[String]) -> Vec<Span<'static>> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut at = 0;
    for (a, b) in crate::core::app::chips::chip_ranges(text) {
        if a > at {
            out.push(Span::styled(chars[at..a].iter().collect::<String>(), base));
        }
        let label: String = chars[a + 1..b - 1].iter().collect();
        let style = match hot {
            Some((ha, hb, s)) if ha == a + offset && hb == b + offset => s,
            _ if gone.iter().any(|g| *g == format!("{}{label}{}", crate::core::app::chips::OPEN, crate::core::app::chips::CLOSE)) => chip[2],
            _ if label.starts_with(crate::core::app::CHAT_MARK) => chip[1],
            _ => chip[0],
        };
        out.push(Span::styled(format!(" {label} "), style));
        at = b;
    }
    // A chip cut by the wrap: its marks show as spaces.
    let rest: String = chars[at..].iter().map(|c| if *c == crate::core::app::chips::OPEN || *c == crate::core::app::chips::CLOSE { ' ' } else { *c }).collect();
    if !rest.is_empty() {
        out.push(Span::styled(rest, base));
    }
    out
}
