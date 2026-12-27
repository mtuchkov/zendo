//! The line numbers of the note pane for a code file (FILES-121).
use super::gutter_rows;

// FILES-121, FILES-125: the lines of a joined paragraph of a rendered comment share its first row:
// that row shows the number of the first of them, and the rows that go on with the paragraph show
// none; the cursor on the paragraph lights that number.
#[test]
fn a_joined_paragraph_shows_the_number_of_its_first_line() {
    let rows = [0, 0, 1, 2, 2, 4];
    let numbers = gutter_rows((10, &rows), 0, 6, Some(0));
    assert_eq!(
        numbers,
        [
            Some((10, true)),
            Some((12, false)),
            Some((13, false)),
            None,
            Some((15, false)),
            None
        ]
    );
    assert_eq!(
        gutter_rows((10, &rows), 0, 4, Some(3))[2],
        Some((13, true)),
        "a row that goes on with the paragraph"
    );
}
