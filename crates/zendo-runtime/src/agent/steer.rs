//! The steering requests of zendo on the wire, and the reports of the adapter of zendo that come
//! back (ADR 0055, the contract of the adapter): what the core decided, written as it is; the
//! runtime decides nothing (CORE-3).
use super::{Conn, Event, Shared};
use crate::core::shared::agent::{Priority, SteerOutcome, SteerText, ZendoMeta};
use agent_client_protocol::UntypedMessage;
use agent_client_protocol::v1::schema::ContentBlock;
use serde_json::{Map, Value, json};
use std::slice;
use std::sync::Arc;

/// The method of a steering request.
const STEERING: &str = "_session/steering";
/// The notification of the adapter of zendo for a hand-over.
pub(super) const HANDED_OVER: &str = "_zendo/steering/handed_over";

/// The params of a steering request in the session `session`: the priority, the part for the
/// adapter of zendo, and the prompt, each part as `blocks` makes it.
pub(super) fn params_of(
    session: &str,
    priority: Priority,
    zendo: Option<&ZendoMeta>,
    prompt: &[SteerText],
    blocks: impl Fn(&SteerText) -> Vec<ContentBlock>,
) -> Value {
    let to_blocks = |parts: &[SteerText]| -> Value {
        json!(parts.iter().flat_map(&blocks).collect::<Vec<_>>())
    };
    let priority = match priority {
        Priority::Next => "next",
        Priority::Now => "now",
    };
    let mut meta =
        json!({ "steering": { "priority": priority, "idleBehavior": "promptRequired" } });
    if let Some(z) = zendo {
        meta["zendo"] = match z {
            ZendoMeta::Id(id) => json!({ "id": id }),
            ZendoMeta::Sequence(entries) => {
                let entry = |(id, text): &(String, Option<SteerText>)| match text {
                    Some(t) => json!({ "id": id, "prompt": to_blocks(slice::from_ref(t)) }),
                    None => json!({ "id": id }),
                };
                json!({ "sequence": entries.iter().map(entry).collect::<Vec<_>>() })
            }
        };
    }
    json!({ "sessionId": session, "prompt": to_blocks(prompt), "_meta": meta })
}

/// The outcome of the answer `answer` of a steering request (ADR 0055).
pub(super) fn outcome_of(answer: Result<Value, ()>) -> SteerOutcome {
    let Ok(v) = answer else {
        return SteerOutcome::Failed;
    };
    match v["outcome"].as_str() {
        Some("injected") if v["_meta"]["zendo"]["held"] == json!(true) => SteerOutcome::Held,
        Some("injected") => SteerOutcome::Injected,
        Some("promptRequired") => SteerOutcome::PromptRequired,
        _ => SteerOutcome::Failed,
    }
}

/// The ids that the adapter of zendo dropped, from the meta of the end of a turn (CLAUDE-75).
pub(super) fn dropped_in(meta: Option<&Map<String, Value>>) -> Option<Vec<String>> {
    let ids = meta?.get("zendo")?.get("dropped")?.as_array()?;
    Some(
        ids.iter()
            .filter_map(|v| v.as_str().map(String::from))
            .collect(),
    )
}

/// The ids that the adapter of zendo dropped, from the data of the error of a turn (CLAUDE-75).
pub(super) fn dropped_in_error(data: Option<&Value>) -> Option<Vec<String>> {
    dropped_in(data?.get("_meta")?.as_object())
}

/// What `initialize` announced: the version of the hold of the adapter of zendo, and whether the
/// agent takes a steering request (CLAUDE-78).
pub(super) fn steering_in(meta: Option<&Map<String, Value>>) -> (Option<u32>, bool) {
    let Some(meta) = meta else {
        return (None, false);
    };
    let version = meta
        .get("zendo")
        .and_then(|z| z["steering"]["version"].as_u64())
        .and_then(|v| u32::try_from(v).ok());
    (version, meta.contains_key("steering"))
}

/// The ids of a hand-over notification of the adapter of zendo, and its session.
pub(super) fn handed_over_in(params: &Value) -> Option<(String, Vec<String>)> {
    let session = params["sessionId"].as_str()?.to_string();
    let ids = params["ids"].as_array()?;
    Some((
        session,
        ids.iter()
            .filter_map(|v| v.as_str().map(String::from))
            .collect(),
    ))
}

/// A steering request for the turn of the thread `key`; its answer comes back with `ticket`. A
/// thread with no session has no turn: the message is not taken (CLAUDE-82).
pub(super) fn steer(conn: &Conn, key: String, ticket: String, params: impl FnOnce(&str) -> Value) {
    let shared: Arc<Shared> = conn.shared.clone();
    let Some(id) = conn.sessions.get(&key) else {
        let outcome = SteerOutcome::Failed;
        return shared.emit(Event::Steered {
            key,
            ticket,
            outcome,
        });
    };
    let request = UntypedMessage::new(STEERING, params(&id.0));
    let cx = conn.cx.clone();
    let spawned = conn.cx.spawn(async move {
        let answer = match request {
            Ok(r) => cx.send_request(r).block_task().await.map_err(drop),
            Err(_) => Err(()),
        };
        let outcome = outcome_of(answer);
        shared.emit(Event::Steered {
            key,
            ticket,
            outcome,
        });
        Ok(())
    });
    drop(spawned);
}

#[cfg(test)]
#[path = "steer_tests.rs"]
mod tests;
