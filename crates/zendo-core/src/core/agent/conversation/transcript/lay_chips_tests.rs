//! The places of the chips come from the laying of the chips, not from their look (MODEL-7,
//! CLAUDE-63).
use super::{MessageChips, Row, chip_inks, chip_places, piece};
use crate::core::agent::conversation::transcript::lay;
use crate::text::rejoin::{self, Part};

/// The texts of the chips at the places, in order.
fn texts(places: &MessageChips) -> Vec<&str> {
    places.iter().map(|p| p.3.as_str()).collect()
}

// MODEL-7, CLAUDE-63 (review W51X-6): two chips of the same look next to each other are two
// chips; a piece in the ink of a chip that the laying did not mark is no chip, and a piece of one
// space that goes on a chip is a place of that chip, not the start of the next one.
#[test]
fn a_chip_is_told_by_its_mark_not_by_its_look() {
    let [file, ..] = chip_inks();
    let contents = vec!["a".to_string(), "b".to_string()];
    let rows = vec![
        Row::of(vec![
            piece(" ", file.chip(0)),
            piece("a ", file.chip(0)),
            piece(" ", file.chip(1)),
            piece("b", file.chip(1)),
        ]),
        Row::of(vec![
            piece(" ", file.chip(1)),
            piece(" x ", file),
            piece(" ", file),
        ]),
    ];
    let places = chip_places(&rows, &contents);
    assert_eq!(
        places.iter().map(|p| (p.0, p.1, p.2)).collect::<Vec<_>>(),
        vec![(0, 0, 1), (0, 1, 2), (0, 3, 1), (0, 4, 1), (1, 0, 1)]
    );
    assert_eq!(texts(&places), ["a", "a", "b", "b", "b"]);
}

// MODEL-7, CLAUDE-63 (review W51X-6), CLAUDE-70: in a message of the user, chips of one look side
// by side keep their texts, a text that looks like a chip is none, and a chip whose last space
// wraps to a row of its own does not shift the chips after it; the space before its label, which
// the wrap leaves at the end of the row before, is no place of it.
#[test]
fn the_chips_of_a_message_are_where_they_were_laid() {
    let (_, places) = lay::user_inked("⟦x⟧⟦y⟧ [ x ] ⟦x⟧", 40);
    assert_eq!(texts(&places), ["x", "x", "y", "y", "x", "x"]);
    let (_, places) = lay::user_inked("⟦abcdefghijklmnopq⟧ ⟦x⟧", 12);
    let long = "abcdefghijklmnopq".to_string();
    let want = [
        (1, 3, 8, &long),
        (2, 3, 8, &long),
        (3, 3, 1, &long),
        (3, 5, 1, &"x".to_string()),
        (3, 6, 2, &"x".to_string()),
    ];
    assert_eq!(
        places,
        want.map(|(r, x, w, t)| (r, x, w, t.clone())),
        "the last space of the long chip is on a row of its own"
    );
}

// CLAUDE-62, CLAUDE-70: a chip that does not fit the rest of a row of a question moves whole to
// the next row, with the space before its label: the row before it ends with no cell in the color
// of the chip.
#[test]
fn a_moved_chip_leaves_no_cell_of_its_color_behind() {
    let (rows, places) = lay::user_inked("ask about it ⟦one two⟧", 20);
    assert!(
        rows[0]
            .pieces()
            .iter()
            .all(|(_, tone)| tone.ink.chip.is_none()),
        "the first row has no part of the chip: {:?}",
        rows[0].pieces()
    );
    assert_eq!(
        places.iter().map(|p| (p.0, p.1, p.2)).collect::<Vec<_>>(),
        [(1, 3, 1), (1, 4, 8)],
        "the whole chip, with the space before its label, starts the second row"
    );
}

// CLAUDE-62, CLAUDE-70: only the space before the label of a chip that goes on in the next row
// leaves the chip; the last space of a chip at the end of a message, on a row of its own, stays a
// place of the chip, as it does when a text follows.
#[test]
fn the_last_space_of_a_chip_at_the_end_stays_its_place() {
    let long = "abcdefghijklmnopq";
    let (_, alone) = lay::user_inked(&format!("⟦{long}⟧"), 12);
    let (_, followed) = lay::user_inked(&format!("⟦{long}⟧ ⟦x⟧"), 12);
    let of_long = |places: &MessageChips| -> Vec<(usize, u16, u16)> {
        places
            .iter()
            .filter(|p| p.3 == long)
            .map(|p| (p.0, p.1, p.2))
            .collect()
    };
    assert_eq!(of_long(&alone), [(1, 3, 8), (2, 3, 8), (3, 3, 1)]);
    assert_eq!(of_long(&alone), of_long(&followed));
}

// CLAUDE-70, PANES-70: a copy of a message whose chip moved to the next row joins the two rows with
// one space: the space before the label that moved with the chip is part of the lead of its row.
#[test]
fn a_moved_chip_joins_the_row_above_with_one_space() {
    let (rows, _) = lay::user_inked("ask about it ⟦one two⟧", 20);
    let texts: Vec<String> = rows
        .iter()
        .map(|row| row.pieces().iter().map(|(text, _)| text.as_str()).collect())
        .collect();
    let parts: Vec<Part> = texts
        .iter()
        .zip(&rows)
        .map(|(text, row)| Part::whole(text, row.cont))
        .collect();
    assert_eq!(rejoin::joined(&parts), " › ask about it one\u{a0}two");
}

/// The copy of the rows of a message as PANES-70 joins them, with each run of spaces as one.
fn copy_of(message: &str, w: usize) -> String {
    let (rows, _) = lay::user_inked(message, w);
    let texts: Vec<String> = rows
        .iter()
        .map(|row| row.pieces().iter().map(|(text, _)| text.as_str()).collect())
        .collect();
    let parts: Vec<Part> = texts
        .iter()
        .zip(&rows)
        .map(|(text, row)| Part::whole(text, row.cont))
        .collect();
    rejoin::joined(&parts)
        .split(' ')
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

// CLAUDE-70, PANES-70 (review B-4): at each width, the copy of a message whose chips the wrap moved
// or cut has the same text as the copy of the message on one row: no row after a moved chip loses
// a char of the row above it.
#[test]
fn the_copy_of_a_message_with_chips_is_the_same_at_each_width() {
    let messages = [
        "ask about it ⟦one two⟧ and more more more words here",
        "foo⟦one two three⟧bar and the rest of it goes on",
        "see ⟦/path/to/a/file.rs:10⟧ now and then some more",
        "w ⟦a b⟧⟦c d⟧⟦e f⟧ and some words after them",
    ];
    for message in messages {
        let whole = copy_of(message, 300);
        for w in 8..=60 {
            assert_eq!(copy_of(message, w), whole, "{message:?} at the width {w}");
        }
    }
}

// CLAUDE-70 (review): a chip that fits the next row with the space before its label moves whole,
// with that space, also when the text after it would fill that row: the text goes on in the row
// after it, and the copy stays the text of the message.
#[test]
fn a_moved_chip_keeps_its_space_when_the_text_after_it_fills_the_row() {
    let message = "ask about it ⟦one two⟧ abcdefg";
    let (rows, places) = lay::user_inked(message, 20);
    assert_eq!(
        places.iter().map(|p| (p.0, p.1, p.2)).collect::<Vec<_>>(),
        [(1, 3, 1), (1, 4, 8)],
        "the whole chip, with the space before its label, starts the second row"
    );
    let third: String = rows[2].pieces().iter().map(|(t, _)| t.as_str()).collect();
    assert_eq!(third.trim(), "abcdefg", "the text after the chip goes on");
    assert_eq!(copy_of(message, 20), copy_of(message, 300));
}
