//! Forks of sessions and their modes, for the tests of side chats and forks (ADR 0032): the mock
//! agent forks a session unless `ZENDO_MOCK_NO_FORK` is set, offers the modes `default` and
//! `read-only` unless `ZENDO_MOCK_NO_MODES` is set, and keeps records in `.zendo` of the folder of
//! the session: `mock-forks.json` for each fork, and, with `ZENDO_MOCK_RECORD_PROMPTS`,
//! `mock-prompts.json` for each prompt with the mode of its session. With `ZENDO_MOCK_FORK_META` a
//! fork answers with `_meta.zendo.fork` as the adapter of zendo does: `match` names the parent
//! and the start of its last prompt, `parent` names another parent, `message` another message.
use super::{NEXT, Ordering, PathBuf, Result, settings};
use agent_client_protocol::v1::schema::{
    ForkSessionRequest, ForkSessionResponse, SessionMode, SessionModeState, SetSessionModeRequest,
    SetSessionModeResponse,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Mutex;
use std::{env, fs, process};

/// The folder of each session, by its id.
static DIRS: Mutex<BTreeMap<String, PathBuf>> = Mutex::new(BTreeMap::new());
/// The mode that zendo set for each session.
static MODES: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());
/// The last prompt of each session; a fork starts with the one of its parent.
static LAST: Mutex<BTreeMap<String, String>> = Mutex::new(BTreeMap::new());

/// The prompt `text` is the last one of session `id`.
pub(crate) fn last_prompt(id: &str, text: &str) {
    LAST.lock()
        .unwrap()
        .insert(id.to_string(), text.to_string());
}

/// `_meta.zendo.fork` of the fork of `parent`, as `ZENDO_MOCK_FORK_META` asks: the parent and the
/// first 200 code points of the last prompt of the copy, or another of either.
fn fork_meta(parent: &str) -> Option<serde_json::Map<String, Value>> {
    let how = env::var("ZENDO_MOCK_FORK_META").ok()?;
    let kept = super::threads::last(parent);
    let last = kept.or_else(|| LAST.lock().unwrap().get(parent).cloned());
    let last: Option<String> = last.map(|t| t.chars().take(200).collect());
    let (parent, last) = match how.as_str() {
        "parent" => ("mock-another-session".to_string(), last),
        "message" => (
            parent.to_string(),
            Some("a question of another thread".into()),
        ),
        _ => (parent.to_string(), last),
    };
    let meta = json!({ "zendo": { "fork": { "parent": parent, "lastUserMessage": last } } });
    meta.as_object().cloned()
}

/// The mock agent forks sessions.
pub(crate) fn can_fork() -> bool {
    env::var_os("ZENDO_MOCK_NO_FORK").is_none()
}

/// The modes of a session: `default` and `read-only`, or none.
pub(crate) fn modes() -> Option<SessionModeState> {
    if env::var_os("ZENDO_MOCK_NO_MODES").is_some() {
        return None;
    }
    Some(SessionModeState::new(
        "default",
        vec![
            SessionMode::new("default", "Default"),
            SessionMode::new("read-only", "Read-only"),
        ],
    ))
}

/// Remember the folder of session `id`.
pub(crate) fn remember(id: &str, cwd: &Path) {
    DIRS.lock()
        .unwrap()
        .insert(id.to_string(), cwd.to_path_buf());
}

/// The folder of session `id`, when the mock agent knows it.
pub(crate) fn dir_of(id: &str) -> Option<PathBuf> {
    DIRS.lock().unwrap().get(id).cloned()
}

/// Change the list `name` in `.zendo` of the folder of session `id`.
fn change(id: &str, name: &str, f: impl FnOnce(&mut Vec<Value>)) {
    let Some(dir) = dir_of(id) else {
        return;
    };
    let path = dir.join(".zendo").join(name);
    let mut list: Vec<Value> = fs::read_to_string(&path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    f(&mut list);
    let _ = fs::write(path, serde_json::to_string(&list).unwrap_or_default());
}

/// Fork a session: a new id with the same folder, and a record with the parent, the id and the MCP
/// servers of the fork.
pub(crate) fn fork(req: ForkSessionRequest) -> Result<ForkSessionResponse> {
    if !can_fork() {
        return Err(agent_client_protocol::Error::method_not_found());
    }
    // With `ZENDO_MOCK_FAIL_FORK` a fork fails once in a while, as a busy agent may: here, each time.
    if env::var_os("ZENDO_MOCK_FAIL_FORK").is_some() {
        return Err(agent_client_protocol::Error::internal_error());
    }
    let id = format!(
        "mock-{}",
        process::id() as u64 * 1000 + NEXT.fetch_add(1, Ordering::Relaxed)
    );
    remember(&id, &req.cwd);
    super::threads::copy(&req.session_id.0, &id);
    let servers = serde_json::to_value(&req.mcp_servers).unwrap_or_default();
    let parent = req.session_id.0.as_ref();
    // The parent lives in the folder of the fork, also when it was not loaded since a restart.
    if dir_of(parent).is_none() {
        remember(parent, &req.cwd);
    }
    let meta = fork_meta(parent);
    let last = LAST.lock().unwrap().get(parent).cloned();
    if let Some(last) = last {
        last_prompt(&id, &last);
    }
    // The prompts that the parent had at the fork: the history that the fork holds (FORK-13).
    let before = prompts_of(&req.cwd, parent);
    change(&id, "mock-forks.json", |l| {
        l.push(
            json!({ "parent": parent, "id": id, "mcp_servers": servers, "parent_prompts": before }),
        )
    });
    Ok(ForkSessionResponse::new(id.clone())
        .modes(modes())
        .config_options(settings(&id))
        .meta(meta))
}

/// The number of the prompts of session `id` that `mock-prompts.json` in the folder `dir` records.
fn prompts_of(dir: &Path, id: &str) -> usize {
    let path = dir.join(".zendo").join("mock-prompts.json");
    let list: Vec<Value> = fs::read_to_string(path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    list.iter().filter(|p| p["session"] == id).count()
}

/// Set the mode of a session; with `ZENDO_MOCK_REFUSE_MODE` the mock agent refuses.
pub(crate) fn set_mode(req: SetSessionModeRequest) -> Result<SetSessionModeResponse> {
    if env::var_os("ZENDO_MOCK_REFUSE_MODE").is_some() {
        return Err(agent_client_protocol::Error::invalid_params());
    }
    MODES
        .lock()
        .unwrap()
        .insert(req.session_id.0.to_string(), req.mode_id.0.to_string());
    Ok(SetSessionModeResponse::new())
}

/// Mark the fork `id` as closed in its record; a session that is not a fork leaves no record.
pub(crate) fn closed(id: &str) {
    let Some(dir) = DIRS.lock().unwrap().get(id).cloned() else {
        return;
    };
    if !dir.join(".zendo/mock-forks.json").exists() {
        return;
    }
    change(id, "mock-forks.json", |l| {
        l.iter_mut()
            .filter(|f| f["id"] == id)
            .for_each(|f| f["closed"] = json!(true))
    });
}

/// Record a prompt of session `id` with the mode of the session, when the tests ask for it.
pub(crate) fn record_prompt(id: &str, text: &str) {
    if env::var_os("ZENDO_MOCK_RECORD_PROMPTS").is_none() {
        return;
    }
    let mode = MODES
        .lock()
        .unwrap()
        .get(id)
        .cloned()
        .unwrap_or_else(|| "default".into());
    change(id, "mock-prompts.json", |l| {
        l.push(json!({ "session": id, "mode": mode, "text": text }))
    });
}
