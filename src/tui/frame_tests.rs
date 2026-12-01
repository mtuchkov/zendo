//! What the end of a draw tells the core.
use super::*;

// VIEW-10, RESP-1: the draw after messages tells the core that it ended; one more frame of an
// animation calls no `update`.
#[test]
fn only_a_draw_after_messages_calls_update() {
    assert!(matches!(Redraw::Messages.told(), Some(Msg::Drawn)));
    assert!(Redraw::Frame.told().is_none());
}
