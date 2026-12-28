use super::{dropped_in, dropped_in_error, outcome_of, params_of, steering_in};
use crate::core::shared::agent::{Priority, SteerOutcome, SteerText, ZendoMeta};
use agent_client_protocol::v1::schema::{ContentBlock, TextContent};
use serde_json::json;

/// Each part as one text block, as the runtime gives them without attachments.
fn texts(t: &SteerText) -> Vec<ContentBlock> {
    vec![ContentBlock::Text(TextContent::new(t.text.clone()))]
}

fn text(t: &str) -> SteerText {
    SteerText {
        text: t.into(),
        attach: Vec::new(),
    }
}

// INTER-1, INTER-7, CLAUDE-79 (the contract of the adapter, §2, §3, §7): a steering request goes
// with its priority and "promptRequired", the id or the sequence for the adapter of zendo, and the
// prompt in order.
#[test]
fn a_steering_request_has_the_wire_form_of_the_contract() {
    let held = params_of(
        "s1",
        Priority::Next,
        Some(&ZendoMeta::Id("z1".into())),
        &[text("a")],
        texts,
    );
    assert_eq!(
        held,
        json!({ "sessionId": "s1", "prompt": [{ "type": "text", "text": "a" }],
                "_meta": { "steering": { "priority": "next", "idleBehavior": "promptRequired" },
                           "zendo": { "id": "z1" } } })
    );
    let sequence = ZendoMeta::Sequence(vec![("z1".into(), None), ("z2".into(), Some(text("b")))]);
    let now = params_of("s1", Priority::Now, Some(&sequence), &[], texts);
    assert_eq!(
        now,
        json!({ "sessionId": "s1", "prompt": [],
                "_meta": { "steering": { "priority": "now", "idleBehavior": "promptRequired" },
                           "zendo": { "sequence": [ { "id": "z1" },
                                                    { "id": "z2", "prompt": [{ "type": "text", "text": "b" }] } ] } } })
    );
    let codex = params_of("s1", Priority::Now, None, &[text("b"), text("c")], texts);
    assert_eq!(codex["_meta"].get("zendo"), None);
    assert_eq!(codex["prompt"].as_array().map(Vec::len), Some(2));
}

// INTER-1, CLAUDE-82, ADR 0055: the answer of a steering request is its outcome: held by the
// adapter of zendo, taken, no turn, or not taken.
#[test]
fn the_answer_of_a_steering_request_is_its_outcome() {
    let held = json!({ "outcome": "injected", "_meta": { "zendo": { "held": true } } });
    assert_eq!(outcome_of(Ok(held)), SteerOutcome::Held);
    assert_eq!(
        outcome_of(Ok(json!({ "outcome": "injected" }))),
        SteerOutcome::Injected
    );
    let idle = json!({ "outcome": "promptRequired", "reason": "noRunningTurn" });
    assert_eq!(outcome_of(Ok(idle)), SteerOutcome::PromptRequired);
    assert_eq!(outcome_of(Ok(json!({}))), SteerOutcome::Failed);
    assert_eq!(outcome_of(Err(())), SteerOutcome::Failed);
}

// CLAUDE-75 (the contract of the adapter, §4): the drop report comes in the meta of the end of a
// turn, or in the data of the error of a turn that failed; none where the adapter sends none.
#[test]
fn the_drop_report_comes_with_the_end_or_the_error_of_a_turn() {
    let meta = json!({ "zendo": { "dropped": ["z1", "z2"] } });
    assert_eq!(
        dropped_in(meta.as_object()),
        Some(vec!["z1".to_string(), "z2".to_string()])
    );
    assert_eq!(dropped_in(json!({}).as_object()), None);
    assert_eq!(dropped_in(None), None);
    let data = json!({ "_meta": { "zendo": { "dropped": ["z3"] } } });
    assert_eq!(dropped_in_error(Some(&data)), Some(vec!["z3".to_string()]));
    assert_eq!(dropped_in_error(Some(&json!("text"))), None);
}

// CLAUDE-78, CLAUDE-79 (the contract of the adapter, §1): `initialize` tells the version of the
// hold of the adapter of zendo, and whether the agent takes a steering request at all.
#[test]
fn the_announcement_tells_the_hold_and_the_steering() {
    let zendo = json!({ "zendo": { "steering": { "version": 1, "hold": true } }, "steering": {} });
    assert_eq!(steering_in(zendo.as_object()), (Some(1), true));
    assert_eq!(
        steering_in(json!({ "steering": {} }).as_object()),
        (None, true)
    );
    assert_eq!(steering_in(None), (None, false));
}

// CLAUDE-73, CLAUDE-77, CLAUDE-78 (the contract of the adapter, §0): zendo declares sub-agents, so
// that a stop spares them, and the hold of the adapter of zendo in its version 1.
#[test]
fn zendo_declares_sub_agents_and_the_hold() {
    let caps = serde_json::to_value(super::super::conn::capabilities()).expect("the capabilities");
    assert_eq!(caps["subagents"], json!({}), "{caps}");
    assert_eq!(caps["_meta"]["zendo"]["steering"], json!(1), "{caps}");
}
