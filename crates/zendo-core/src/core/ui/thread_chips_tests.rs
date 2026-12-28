use super::{CHAT_MARK, CLOSE, ChipPart, OPEN, chip_parts};

/// A chip of the label `label`, in its marks.
fn chip(label: &str) -> String {
    format!("{OPEN}{label}{CLOSE}")
}

// CLAUDE-46, MODEL-7: each part of a line with chips names its kind and no color: the text around
// the chips, a chip of a file, a chip of the chat, a chip whose file is gone, and the hot chip.
#[test]
fn the_parts_of_a_line_name_the_kind_of_each_chip() {
    let chat = format!("{CHAT_MARK}said");
    let text = format!(
        "a {} b {}{}{}",
        chip("x.rs"),
        chip(&chat),
        chip("gone.md"),
        chip("hot")
    );
    let (len, hot) = (text.chars().count(), text.chars().count() - 5);
    let parts = chip_parts(&text, (0, len), Some((hot, hot + 5)), &[chip("gone.md")]);
    let want = [
        ("a ".to_string(), ChipPart::Text),
        (" x.rs ".to_string(), ChipPart::Chip(0)),
        (" b ".to_string(), ChipPart::Text),
        (format!(" {chat} "), ChipPart::Chip(1)),
        (" gone.md ".to_string(), ChipPart::Chip(2)),
        (" hot ".to_string(), ChipPart::Hot),
    ];
    assert_eq!(parts, want);
}

// CLAUDE-62, CLAUDE-70: a chip that the wrap cuts, as a chip wider than a row, keeps its kind in
// each part, on each row; its marks show as spaces.
#[test]
fn a_chip_cut_by_the_wrap_keeps_its_kind_in_each_part() {
    let line = format!("a {} b", chip("x.rs"));
    assert_eq!(
        chip_parts(&line, (0, 6), None, &[]),
        [
            ("a ".to_string(), ChipPart::Text),
            (" x.r".to_string(), ChipPart::Chip(0))
        ]
    );
    assert_eq!(
        chip_parts(&line, (6, 10), None, &[chip("x.rs")]),
        [
            ("s ".to_string(), ChipPart::Chip(2)),
            (" b".to_string(), ChipPart::Text)
        ],
        "the kind comes from the whole chip"
    );
    assert_eq!(
        chip_parts(&line, (6, 10), Some((2, 8)), &[]),
        [
            ("s ".to_string(), ChipPart::Hot),
            (" b".to_string(), ChipPart::Text)
        ],
        "the hot chip is hot in each part"
    );
    assert!(chip_parts("", (0, 0), None, &[]).is_empty());
}

// CLAUDE-61, CLAUDE-62 (review): only the two marks of a chip show as spaces; an escaped mark in
// its label stays text.
#[test]
fn an_escaped_mark_in_a_label_stays_text() {
    let line = chip("a \\⟧ b");
    let len = line.chars().count();
    assert_eq!(
        chip_parts(&line, (0, len), None, &[]),
        [(" a \\⟧ b ".to_string(), ChipPart::Chip(0))]
    );
    assert_eq!(
        chip_parts(&line, (0, 4), None, &[]),
        [(" a \\".to_string(), ChipPart::Chip(0))],
        "the part of a cut chip on its first row"
    );
    assert_eq!(
        chip_parts(&line, (4, len), None, &[]),
        [("⟧ b ".to_string(), ChipPart::Chip(0))],
        "the part on its second row keeps the escaped mark"
    );
}
