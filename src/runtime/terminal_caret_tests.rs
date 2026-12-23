use super::{Caret, seq};
use crate::core::shared::theme::CARET;

// FLOAT-16: the block of the float in the caret color; out of the float, the color of the
// terminal, as a block in read mode and a bar where you type.
#[test]
fn the_look_of_the_cursor_is_its_sequences() {
    assert_eq!(
        seq(Caret {
            block: true,
            color: Some(CARET)
        }),
        "\x1b[1 q\x1b]12;#C8442B\x1b\\"
    );
    assert_eq!(
        seq(Caret {
            block: true,
            color: None
        }),
        "\x1b[1 q\x1b]112\x1b\\"
    );
    assert_eq!(
        seq(Caret {
            block: false,
            color: None
        }),
        "\x1b[5 q\x1b]112\x1b\\"
    );
}
