//! The chips in the messages of the user in the chat and in the chat input: their spans, their
//! places in the wrapped rows, and their labels (CLAUDE-46, CLAUDE-62 to CLAUDE-64).
use super::*;

/// The spans of a message with its chips, and the text in the marks of each chip. A label keeps
/// its words together, so that the wrap does not cut a chip between words.
pub(super) fn message_spans(text: &str, base: Style, chip: [Style; 3]) -> (Vec<Span<'static>>, Vec<String>) {
    let chars: Vec<char> = text.chars().collect();
    let (mut out, mut contents, mut at) = (Vec::new(), Vec::new(), 0);
    for (a, b) in crate::core::app::chips::chip_ranges(text) {
        if a > at {
            out.push(Span::styled(chars[at..a].iter().collect::<String>(), base));
        }
        let content: String = chars[a + 1..b - 1].iter().collect();
        let label = crate::core::app::chips::label_of(&content);
        let style = if label.starts_with(crate::core::app::CHAT_MARK) { chip[1] } else { chip[0] };
        out.push(Span::styled(format!(" {} ", label.replace(' ', "\u{a0}")), style));
        contents.push(content);
        at = b;
    }
    if at < chars.len() {
        out.push(Span::styled(chars[at..].iter().collect::<String>(), base));
    }
    (out, contents)
}

/// The places of the chips in the wrapped lines of a message: a chip starts with its span of one
/// space, and each of its spans is a place of it.
pub(super) fn chip_places(lines: &[Line<'static>], t: &Theme, contents: &[String]) -> MessageChips {
    let is_chip = |s: &Span| s.style.fg == Some(t.bg) && (s.style.bg == Some(t.acc2) || s.style.bg == Some(t.add));
    let mut k: Option<usize> = None;
    let mut out = MessageChips::new();
    for (row, l) in lines.iter().enumerate() {
        let mut x = 0u16;
        for s in &l.spans {
            let w = s.content.width() as u16;
            if is_chip(s) {
                if s.content == " " {
                    k = Some(k.map_or(0, |k| k + 1));
                }
                out.extend(k.and_then(|k| contents.get(k)).map(|c| (row, x, w, c.clone())));
            }
            x += w;
        }
    }
    out
}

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

/// The styles of a chip: a selection or a file, text from the chat, and a chip whose file is gone
/// (CLAUDE-46).
pub fn chip_styles(t: &Theme) -> [Style; 3] {
    [Style::new().fg(t.bg).bg(t.acc2), Style::new().fg(t.bg).bg(t.add), Style::new().fg(t.bg).bg(t.del)]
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
