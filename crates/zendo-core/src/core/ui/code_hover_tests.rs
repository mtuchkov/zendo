//! The hover on the screen: where it stands, how large it is, and its code in the colors of the
//! language of the file.
use super::{Rect, place};

// NAV-11: the hover stands under its name; where the room below is too small and the room over the
// name is larger, over it.
#[test]
fn the_hover_stands_under_the_name_or_over_it() {
    let (col, pane) = (Rect::new(10, 2, 60, 30), Rect::new(8, 0, 64, 32));
    assert_eq!(
        place(col, pane, (20, 5), (30, 6)),
        Some(Rect::new(20, 6, 30, 6)),
        "under the name"
    );
    assert_eq!(
        place(col, pane, (20, 28), (30, 6)),
        Some(Rect::new(20, 22, 30, 6)),
        "over the name near the bottom"
    );
    assert_eq!(
        place(col, pane, (20, 26), (30, 6)),
        Some(Rect::new(20, 20, 30, 6)),
        "5 rows below are too few"
    );
    assert_eq!(
        place(col, pane, (20, 25), (30, 6)),
        Some(Rect::new(20, 26, 30, 6)),
        "6 rows below are enough"
    );
}

// NAV-13: the hover is at most as wide as the text column and half as high as the note pane, and
// stays in the column.
#[test]
fn the_hover_is_at_most_the_column_wide_and_half_the_pane_high() {
    let (col, pane) = (Rect::new(10, 2, 60, 30), Rect::new(8, 0, 64, 32));
    assert_eq!(
        place(col, pane, (12, 3), (200, 100)),
        Some(Rect::new(10, 4, 60, 16))
    );
    assert_eq!(
        place(col, pane, (60, 3), (30, 4)),
        Some(Rect::new(40, 4, 30, 4)),
        "it moves left to stay in the column"
    );
    assert_eq!(
        place(col, Rect::new(8, 0, 64, 4), (12, 3), (30, 6)),
        None,
        "no room for a row of text"
    );
}
