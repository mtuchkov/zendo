use super::{strip_fork, strip_side};

// ASIDE-7: `/side` and `/btw` are commands of zendo with an optional question.
#[test]
fn side_and_btw_are_commands_of_zendo() {
    assert_eq!(
        strip_side("/side what does it do?"),
        Some("what does it do?")
    );
    assert_eq!(strip_side("/btw why"), Some("why"));
    assert_eq!(strip_side("/side"), Some(""));
    assert_eq!(strip_side("/sidebar"), None);
    assert_eq!(strip_side("a /side b"), None);
}

// FORK-6: `/fork` is a command of zendo with an optional question.
#[test]
fn fork_is_a_command_of_zendo() {
    assert_eq!(strip_fork("/fork try it"), Some("try it"));
    assert_eq!(strip_fork("/fork"), Some(""));
    assert_eq!(strip_fork("/forked"), None);
}
