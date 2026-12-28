//! The chips in the messages of the user in the chat with no theme: their pieces and their places
//! in the wrapped rows (CLAUDE-62 to CLAUDE-64, MODEL-7).
use super::MessageChips;
use crate::core::shared::{CHAT_MARK, chip_text};
use crate::text::ink::{Hue, Ink, Piece, Row, Tone, piece, width_of};
use crate::text::rejoin::Cont;
use unicode_width::UnicodeWidthStr;

/// The pieces of a message with its chips, and the text in the marks of each chip. A label keeps
/// its words together, so that the wrap does not cut a chip between words.
pub(in crate::core) fn message_pieces(
    text: &str,
    base: Ink,
    chip: [Ink; 3],
) -> (Vec<Piece>, Vec<String>) {
    let chars: Vec<char> = text.chars().collect();
    let (mut out, mut contents, mut at) = (Vec::new(), Vec::new(), 0);
    for (a, b) in chip_text::chip_ranges(text) {
        if a > at {
            out.push(piece(chars[at..a].iter().collect::<String>(), base));
        }
        let content: String = chars[a + 1..b - 1].iter().collect();
        let label = chip_text::label_of(&content);
        let ink = if label.starts_with(CHAT_MARK) {
            chip[1]
        } else {
            chip[0]
        };
        out.push(piece(
            format!(" {} ", label.replace(' ', "\u{a0}")),
            ink.chip(contents.len() as u32),
        ));
        contents.push(content);
        at = b;
    }
    if at < chars.len() {
        out.push(piece(chars[at..].iter().collect::<String>(), base));
    }
    (out, contents)
}

/// The rows of a wrapped message with no lone space of a chip at the end of a row before the rest
/// of that chip: the wrap breaks after the space before the label of a chip that does not fit the
/// rest of the row, and that space would stay behind as one cell in the color of the chip
/// (CLAUDE-70). The space goes to the start of the next row, after its indent, while that row has
/// room in `width`; it joins the lead of that row in `conts`, so that a copy keeps one space between
/// the rows, and the text of that row grows by it for the row after it (PANES-70). Else it takes
/// the ink `base` of the text and is no place of the chip. The last space of a chip stays where it
/// is.
pub(in crate::core) fn move_lone_pads(
    rows: &mut [Vec<Piece>],
    conts: &mut [Option<Cont>],
    base: Ink,
    width: usize,
) {
    for below in 1..rows.len() {
        let (above, rest) = rows.split_at_mut(below);
        let (row, next) = (&mut above[below - 1], &mut rest[0]);
        let goes_on = |chip: u32| next.iter().any(|(_, tone)| tone.ink.chip == Some(chip));
        let lone = row.last().is_some_and(|(text, tone)| {
            !text.is_empty() && text.chars().all(|c| c == ' ') && tone.ink.chip.is_some_and(goes_on)
        });
        match row.pop() {
            Some(pad) if lone && width_of(next) + pad.0.width() <= width => {
                lead_grows(conts, below, pad.0.chars().count());
                next.insert(1.min(next.len()), pad);
            }
            Some((text, tone)) if lone => row.push((text, Tone { ink: base, ..tone })),
            Some(other) => row.push(other),
            None => {}
        }
    }
}

/// The marks of the rows after `n` chars go to the start of the row `row`, before its text: they
/// are in its lead, and the row after it finds the end of its text `n` chars later (PANES-70).
fn lead_grows(conts: &mut [Option<Cont>], row: usize, n: usize) {
    if let Some(cont) = conts.get_mut(row).and_then(Option::as_mut) {
        cont.lead += n;
    }
    if let Some(cont) = conts.get_mut(row + 1).and_then(Option::as_mut) {
        cont.above += n;
    }
}

/// The places of the chips in the wrapped rows of a message: each piece that `message_pieces`
/// marked with the number of a chip is a place of that chip. No color, no look and no text tells
/// a chip (MODEL-7).
pub(in crate::core) fn chip_places(rows: &[Row], contents: &[String]) -> MessageChips {
    let mut out = MessageChips::new();
    for (row, l) in rows.iter().enumerate() {
        let mut x = 0u16;
        for (text, tone) in l.pieces() {
            let w = text.width() as u16;
            out.extend(
                tone.ink
                    .chip
                    .and_then(|k| contents.get(k as usize))
                    .map(|c| (row, x, w, c.clone())),
            );
            x += w;
        }
    }
    out
}

/// The inks of a chip: a selection or a file, text from the chat, and a chip whose file is gone
/// (CLAUDE-46).
pub(in crate::core) fn chip_inks() -> [Ink; 3] {
    [
        Ink::of(Hue::Bg).bg(Hue::Acc2),
        Ink::of(Hue::Bg).bg(Hue::Add),
        Ink::of(Hue::Bg).bg(Hue::Del),
    ]
}

#[cfg(test)]
#[path = "lay_chips_tests.rs"]
mod tests;
