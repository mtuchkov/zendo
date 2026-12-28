//! The chips in the messages of the user in the chat with no theme: their pieces and their places
//! in the wrapped rows (CLAUDE-62 to CLAUDE-64, MODEL-7).
use super::MessageChips;
use crate::core::shared::{CHAT_MARK, chip_text};
use crate::text::ink::{Hue, Ink, Piece, Row, Tone, piece};
use crate::text::markdown;
use crate::text::rejoin::Cont;
use std::iter;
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

/// The indent of each row of a message after its first.
const INDENT: &str = "   ";

/// The rows of a wrap and how each continues the row above it (PANES-70).
type Wrapped = (Vec<Vec<Piece>>, Vec<Option<Cont>>);

/// The rows of a wrapped message with no lone space of a chip at the end of a row before the rest
/// of that chip: the wrap breaks after the space before the label of a chip that does not fit the
/// rest of the row, and that space would stay behind as one cell in the color of the chip
/// (CLAUDE-70). The rows from that chip on are wrapped again from `pieces`, with the space at the
/// start of its row after the indent, in the lead of that row for a copy (PANES-70); a chip that
/// does not fit a row with that space leaves it behind in the ink `base` of the text, as no place
/// of the chip. The last space of a chip stays where it is.
pub(in crate::core) fn move_lone_pads(
    rows: &mut Vec<Vec<Piece>>,
    conts: &mut Vec<Option<Cont>>,
    pieces: &[Piece],
    base: Ink,
    width: usize,
) {
    let mut below = 1;
    while below < rows.len() {
        if let Some(chip) = lone_pad(&rows[below - 1], &rows[below]) {
            let pad = rows[below - 1].pop().unwrap_or_default();
            match wrap_from(pieces, chip, width) {
                Some((again, more)) => {
                    let lead = pad.0.chars().count();
                    let cont = conts[below].map(|c| Cont {
                        lead: c.lead + lead,
                        ..c
                    });
                    rows.splice(below.., again);
                    conts.splice(below.., iter::once(cont).chain(more.into_iter().skip(1)));
                }
                None => rows[below - 1].push((pad.0, Tone { ink: base, ..pad.1 })),
            }
        }
        below += 1;
    }
}

/// The rows of `pieces` from the chip `chip` on, and how each continues the row above it: the
/// chip, with the space before its label, starts the first row after the indent. None when the
/// chip does not fit a row with that space.
fn wrap_from(pieces: &[Piece], chip: u32, width: usize) -> Option<Wrapped> {
    let from = pieces
        .iter()
        .position(|(_, tone)| tone.ink.chip == Some(chip))?;
    let (rows, conts) = markdown::wrap_marked(pieces[from..].to_vec(), width, INDENT, INDENT);
    let next = rows.get(1).map_or(&[][..], Vec::as_slice);
    lone_pad(&rows[0], next).is_none().then_some((rows, conts))
}

/// The chip whose space before its label ends `row` alone while the rest of the chip goes on in
/// `next`.
fn lone_pad(row: &[Piece], next: &[Piece]) -> Option<u32> {
    let (text, tone) = row.last()?;
    let chip = tone.ink.chip?;
    let lone = !text.is_empty() && text.chars().all(|c| c == ' ');
    (lone && next.iter().any(|(_, t)| t.ink.chip == Some(chip))).then_some(chip)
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
