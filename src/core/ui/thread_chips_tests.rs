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
    let hot = text.chars().count() - 5;
    let parts = chip_parts(&text, 10, Some((hot + 10, hot + 15)), &[chip("gone.md")]);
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

// CLAUDE-62: a chip that the wrap cuts shows its marks as spaces, in the part of the text.
#[test]
fn a_chip_cut_by_the_wrap_shows_its_marks_as_spaces() {
    let parts = chip_parts(&format!("a {OPEN}x.r"), 0, None, &[]);
    assert_eq!(parts, [("a  x.r".to_string(), ChipPart::Text)]);
    assert!(chip_parts("", 0, None, &[]).is_empty());
}
