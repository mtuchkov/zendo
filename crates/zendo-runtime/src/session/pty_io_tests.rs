//! The output of a program on its screen.
use super::{Mutex, Shared, shown};
use crate::session::screen::Replies;
use std::num::NonZeroU16;

// TERM-46: the time of the output changes while the screen is locked, so that a thread that sees
// the new bytes on the screen sees their time too, and the next snapshot of `Sessions::screens`
// has them: the drag test of `tests/sessions_term/terminal_mouse.rs` reads the screen and then
// draws.
#[test]
fn the_time_of_the_output_is_set_while_the_screen_is_locked() {
    let (rows, cols) = (NonZeroU16::new(4).unwrap(), NonZeroU16::new(20).unwrap());
    let screen = Shared {
        parser: Mutex::new(vt100::Parser::new_with_callbacks(
            rows,
            cols,
            0,
            Replies::default(),
        )),
        waiting: Default::default(),
    };
    let mut locked = None;
    let replies = shown(b"line-200\r\n$ ", &screen, || {
        locked = Some(screen.parser.try_lock().is_err())
    });
    assert_eq!(
        locked,
        Some(true),
        "the time of the output is set while the screen is locked"
    );
    assert!(replies.is_empty(), "the output asks nothing");
    assert!(
        screen.lock().screen().contents().contains("line-200"),
        "the output is on the screen"
    );
}
