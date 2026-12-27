//! The signals of the background processes. The test of a group that runs starts a process, so it
//! is in the root `tests/sessions_term/process_groups.rs` (ADR 0049).
use super::may_stop;

// BG-3, BG-9: zendo signals only the group of a background process: never group 0 (the group of
// the caller), group 1 (every process), or the group of zendo itself; and nothing while the group of
// zendo is unknown.
#[test]
fn zendo_never_signals_its_own_group() {
    assert!(may_stop(230, Some(100)));
    assert!(!may_stop(100, Some(100)), "the group of zendo");
    assert!(!may_stop(0, Some(100)) && !may_stop(1, Some(100)));
    assert!(!may_stop(230, None), "the group of zendo is unknown");
}
