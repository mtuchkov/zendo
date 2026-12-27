//! The width of the text of a wrap.
use super::Wrap;

// DOC-8, DOC-9: the text of prose wraps at its column; the text of code at the code column of the
// pane, as wide as the code and its gutter, at most the pane but 4 and at least 10, without the
// gutter of the number of the lines, which takes at most a quarter of the column.
#[test]
fn a_wrap_gives_the_width_of_its_text() {
    assert_eq!(Wrap::Prose(72).width("any"), 72);
    for (columns, width, lines, wanted) in [
        (120, 100, 9, 100),
        (80, 100, 1234, 71),
        (30, 100, 99, 23),
        (6, 100, 5, 8),
        (200, 80, 0, 80),
    ] {
        let text = "x\n".repeat(lines);
        assert_eq!(
            Wrap::Code { columns, width }.width(&text),
            wanted,
            "{columns} {width} {lines}"
        );
    }
}
