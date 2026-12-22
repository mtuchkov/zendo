use super::{SessionModeState, read_only_mode};
use agent_client_protocol::v1::schema::SessionMode;

fn modes(ids: &[&'static str]) -> SessionModeState {
    SessionModeState::new(
        ids[0],
        ids.iter().map(|id| SessionMode::new(*id, *id)).collect(),
    )
}

// ASIDE-17: Codex has `read-only`, Claude Code has `plan`; `read-only` wins when both are there.
#[test]
fn the_read_only_mode_is_read_only_then_plan() {
    assert_eq!(
        read_only_mode(Some(&modes(&["auto", "read-only", "full-access"]))),
        Some("read-only")
    );
    assert_eq!(
        read_only_mode(Some(&modes(&["default", "acceptEdits", "plan"]))),
        Some("plan")
    );
    assert_eq!(
        read_only_mode(Some(&modes(&["plan", "read-only"]))),
        Some("read-only")
    );
}

// ASIDE-6: an agent without such a mode has no read-only fork.
#[test]
fn an_agent_without_the_mode_has_none() {
    assert_eq!(
        read_only_mode(Some(&modes(&["default", "acceptEdits"]))),
        None
    );
    assert_eq!(read_only_mode(None), None);
}
