use super::{ForkParent, SessionModeState, read_only_mode, told_parent};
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

// FORK-25: the adapter of zendo names the parent of a copy and the start of its last user message
// in `_meta.zendo.fork`; an answer without it, as from Codex, tells nothing.
#[test]
fn the_parent_that_the_adapter_names_is_a_fact_for_the_core() {
    let meta = |v: serde_json::Value| v.as_object().cloned();
    let told = meta(serde_json::json!({
        "zendo": { "fork": { "parent": "s0", "lastUserMessage": "Question: first" } }
    }));
    assert_eq!(
        told_parent(told.as_ref()),
        Some(ForkParent {
            parent: "s0".into(),
            last_user: Some("Question: first".into()),
        })
    );
    let unread = meta(
        serde_json::json!({ "zendo": { "fork": { "parent": "s0", "lastUserMessage": null } } }),
    );
    assert_eq!(told_parent(unread.as_ref()).and_then(|t| t.last_user), None);
    let other = meta(serde_json::json!({ "claudeCode": {} }));
    assert_eq!(told_parent(other.as_ref()), None);
    assert_eq!(told_parent(None), None);
}
