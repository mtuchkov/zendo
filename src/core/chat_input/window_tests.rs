//! The chip window alone (COMP-4).
use super::*;

// COMP-4, CLAUDE-49, CLAUDE-51, CLAUDE-65: a double-click on a chip of a message that brought a
// text opens the window with it; one with only a label says that zendo does not know; `esc`
// closes it.
#[test]
fn the_chip_window_runs_alone() {
    let (mut c, at) = (Composer::default(), Instant::now());
    let content = format!("{}text{}", chips::OPEN, chips::CLOSE);
    c.window(Msg::ClickMessage { content: content.clone(), at });
    assert!(c.view().is_none(), "one click");
    c.window(Msg::ClickMessage { content, at });
    assert!(c.view().is_some(), "a double-click opens the window");
    c.window(Msg::Close);
    assert!(c.view().is_none());
}
