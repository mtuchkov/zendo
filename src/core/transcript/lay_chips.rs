//! The chips in the messages of the user in the chat with no theme: their pieces and their places
//! in the wrapped rows (CLAUDE-62 to CLAUDE-64, MODEL-7).
use super::MessageChips;
use crate::text::ink::{Hue, Ink, Piece, Row, piece};
use unicode_width::UnicodeWidthStr;

/// The pieces of a message with its chips, and the text in the marks of each chip. A label keeps
/// its words together, so that the wrap does not cut a chip between words.
pub(crate) fn message_pieces(text: &str, base: Ink, chip: [Ink; 3]) -> (Vec<Piece>, Vec<String>) {
    let chars: Vec<char> = text.chars().collect();
    let (mut out, mut contents, mut at) = (Vec::new(), Vec::new(), 0);
    for (a, b) in crate::core::shared::chip_text::chip_ranges(text) {
        if a > at {
            out.push(piece(chars[at..a].iter().collect::<String>(), base));
        }
        let content: String = chars[a + 1..b - 1].iter().collect();
        let label = crate::core::shared::chip_text::label_of(&content);
        let ink = if label.starts_with(crate::core::shared::CHAT_MARK) { chip[1] } else { chip[0] };
        out.push(piece(format!(" {} ", label.replace(' ', "\u{a0}")), ink));
        contents.push(content);
        at = b;
    }
    if at < chars.len() {
        out.push(piece(chars[at..].iter().collect::<String>(), base));
    }
    (out, contents)
}

/// The places of the chips in the wrapped rows of a message: a chip starts with its piece of one
/// space, and each of its pieces is a place of it. A piece of a chip has the ink of a chip: no
/// color of a theme tells it (MODEL-7).
pub(crate) fn chip_places(rows: &[Row], contents: &[String]) -> MessageChips {
    let chips = chip_inks();
    let mut k: Option<usize> = None;
    let mut out = MessageChips::new();
    for (row, l) in rows.iter().enumerate() {
        let mut x = 0u16;
        for (text, tone) in l.pieces() {
            let w = text.width() as u16;
            if chips[..2].contains(&tone.ink) {
                if text == " " {
                    k = Some(k.map_or(0, |k| k + 1));
                }
                out.extend(k.and_then(|k| contents.get(k)).map(|c| (row, x, w, c.clone())));
            }
            x += w;
        }
    }
    out
}

/// The inks of a chip: a selection or a file, text from the chat, and a chip whose file is gone
/// (CLAUDE-46).
pub(crate) fn chip_inks() -> [Ink; 3] {
    [Ink::of(Hue::Bg).bg(Hue::Acc2), Ink::of(Hue::Bg).bg(Hue::Add), Ink::of(Hue::Bg).bg(Hue::Del)]
}
