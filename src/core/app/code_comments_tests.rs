//! The comments of documentation in the app (FILES-119, FILES-120); the places of the comments
//! from the tokens are tested in `lsp/tokens_tests.rs`, and the rest in
//! `tests/code_nav/code_comments.rs`.

use super::*;

// FILES-123: only a selection of the note in read mode copies the source of a comment; the cells
// of a selection elsewhere give none.
#[test]
fn the_cells_of_a_selection_outside_the_note_have_no_source() {
    let app = crate::core::app::new::tests::app();
    let cells = ScreenCells {
        note: false,
        origin: (0, 0),
        anchor: (1, 0),
        head: (5, 0),
    };
    assert_eq!(screen_source(&app, cells), None);
}
