//! The threads of the sessions, for the tests of a restart (FORK-1, FORK-5): with
//! `ZENDO_MOCK_THREADS` the mock agent keeps the prompts of each session in
//! `.zendo/mock-threads.json` of the folder of the session; a fork starts with the thread of its
//! parent, as a fork of Claude Code copies the transcript of its parent; and a load replays the
//! thread of the session: each prompt, and an answer that names its question.
use super::{
    ContentBlock, ContentChunk, Cx, Result, SessionId, SessionNotification, SessionUpdate,
    TextContent, forks, say,
};
use serde_json::{Map, Value};
use std::{env, fs};

/// The mock agent keeps the threads of its sessions.
fn on() -> bool {
    env::var_os("ZENDO_MOCK_THREADS").is_some()
}

/// The threads of the folder of session `id`, by session id; none for a session with no folder.
fn read(id: &str) -> Option<Map<String, Value>> {
    let path = forks::dir_of(id)?.join(".zendo/mock-threads.json");
    let text = fs::read_to_string(path).unwrap_or_default();
    Some(serde_json::from_str(&text).unwrap_or_default())
}

/// Change the threads of the folder of session `id`.
fn change(id: &str, f: impl FnOnce(&mut Map<String, Value>)) {
    let (Some(dir), Some(mut all)) = (forks::dir_of(id), read(id)) else {
        return;
    };
    f(&mut all);
    let _ = fs::write(
        dir.join(".zendo/mock-threads.json"),
        Value::Object(all).to_string(),
    );
}

/// The prompt `text` goes into the thread of session `id`.
pub(crate) fn record(id: &str, text: &str) {
    if !on() {
        return;
    }
    change(id, |all| {
        if let Some(list) = all
            .entry(id)
            .or_insert_with(|| Value::Array(Vec::new()))
            .as_array_mut()
        {
            list.push(text.into());
        }
    });
}

/// The fork `to` of session `from` starts with the thread of `from`.
pub(crate) fn copy(from: &str, to: &str) {
    if !on() {
        return;
    }
    change(to, |all| {
        let thread = all.get(from).cloned().unwrap_or(Value::Array(Vec::new()));
        all.insert(to.to_string(), thread);
    });
}

/// The prompts of the thread of session `id`, when the mock agent keeps it.
fn prompts(id: &str) -> Option<Vec<String>> {
    let all = on().then(|| read(id)).flatten()?;
    let list = all.get(id)?.as_array()?;
    Some(
        list.iter()
            .filter_map(|p| p.as_str().map(String::from))
            .collect(),
    )
}

/// The last prompt of the thread of session `id`, when the mock agent keeps it: also after a
/// restart of the mock agent.
pub(crate) fn last(id: &str) -> Option<String> {
    prompts(id)?.pop()
}

/// Replay the thread of session `sid`: each prompt, and an answer that names its question. False
/// when the mock agent keeps no thread of it.
pub(crate) fn replay(cx: &Cx, sid: &SessionId) -> Result<bool> {
    let Some(prompts) = prompts(&sid.0) else {
        return Ok(false);
    };
    for p in prompts {
        cx.send_notification(SessionNotification::new(
            sid.clone(),
            SessionUpdate::UserMessageChunk(ContentChunk::new(ContentBlock::Text(
                TextContent::new(p.clone()),
            ))),
        ))?;
        let question = p.rsplit("Question:").next().unwrap_or("").trim();
        say(cx, sid, &format!("(replayed answer to: {question})"))?;
    }
    Ok(true)
}
