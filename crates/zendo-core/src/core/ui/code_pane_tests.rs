//! The code column, and the width of the text of a wrap that fits it.
use super::code_column;
use crate::core::shared::wrap::Wrap;
use ratatui::layout::Rect;

// DOC-8, DOC-9: the width of the code of an open is the width of the code column that the read
// view draws: the column of the pane with the gutter of the number of the lines, without it.
#[test]
fn the_width_of_code_is_the_one_of_the_code_column() {
    for (columns, width, lines) in [
        (120, 100, 9),
        (80, 100, 1234),
        (30, 100, 99),
        (6, 100, 5),
        (200, 80, 0),
    ] {
        let pane = Rect::new(0, 0, columns, 1);
        let drawn = code_column(pane, width, lines).1.width;
        let text = "x\n".repeat(lines);
        assert_eq!(
            Wrap::Code { columns, width }.width(&text),
            usize::from(drawn),
            "{columns} {width} {lines}"
        );
    }
}
