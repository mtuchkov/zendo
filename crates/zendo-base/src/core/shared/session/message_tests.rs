use super::plain;

// CLIMSG-4: a pasted question comes back between the marks of pasted content; it is the same text.
#[test]
fn the_marks_of_pasted_content_are_not_part_of_the_text() {
    assert_eq!(
        plain("<pasted_content id=\"1\">\none\ntwo\n</pasted_content id=\"1\">\n"),
        "one\ntwo"
    );
    assert_eq!(plain("  hi \n"), "hi");
}
