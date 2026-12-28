//! A fork of a session (ADR 0032): `session/fork` of the agent, and the read-only mode of a side
//! chat (ASIDE-1, ASIDE-2, ASIDE-6, ASIDE-17).
use super::start::Start;
use super::{Agent, Arc, Cmd, Event, HashMap, SessionId, Shared, close_session};
use crate::mcp;
use agent_client_protocol::v1::ConnectionTo;
use agent_client_protocol::v1::schema::{
    ForkSessionRequest, SessionModeState, SetSessionModeRequest,
};
use std::path::Path;

/// What `Cmd::Fork` asks for.
pub(super) struct Fork {
    /// The thread key of the fork.
    pub key: String,
    /// The session id of the thread that the fork comes from.
    pub from: String,
    /// The thread key whose MCP servers the fork gets.
    pub servers_of: String,
    /// The fork may not change anything (a side chat).
    pub read_only: bool,
    /// The start instructions of the fork (CLAUDE-9).
    pub instructions: Option<String>,
}

/// What the connection can do with a fork: whether the agent forks and closes sessions and takes
/// start instructions, and the folder of the sessions.
pub(super) struct Can<'a> {
    pub fork: bool,
    pub close: bool,
    pub takes: bool,
    pub cwd: &'a Path,
}

/// The mode of a read-only fork: `read-only` of Codex, else `plan` of Claude Code; none when the
/// agent offers neither (ASIDE-6, ASIDE-17).
pub(super) fn read_only_mode(modes: Option<&SessionModeState>) -> Option<&'static str> {
    let offered =
        |id: &str| modes.is_some_and(|m| m.available_modes.iter().any(|x| &*x.id.0 == id));
    ["read-only", "plan"].into_iter().find(|id| offered(id))
}

/// Fork the session `f.from` for the thread `f.key`. A read-only fork gets its mode before anything
/// else goes to it; a fork that cannot be read-only is closed at once. Each failure shows in the
/// thread of the fork.
pub(super) async fn fork(
    cx: &ConnectionTo<Agent>,
    shared: &Arc<Shared>,
    can: Can<'_>,
    f: Fork,
) -> Option<SessionId> {
    let fail = |text: String| {
        shared.emit(Event::Error {
            key: Some(f.key.clone()),
            text,
        })
    };
    let refuse = |text: &str| {
        shared.emit(Event::Refused {
            key: f.key.clone(),
            text: text.into(),
        })
    };
    if !can.fork {
        refuse("this agent cannot copy a session, so it has no side chats or forks");
        return None;
    }
    let start = Start {
        cwd: can.cwd,
        text: f.instructions.as_deref(),
        takes: can.takes,
    };
    let req = ForkSessionRequest::new(SessionId::new(f.from.clone()), can.cwd.to_path_buf())
        .mcp_servers(mcp::acp_servers(&f.servers_of))
        .system_prompt(start.system_prompt());
    let r = match cx.send_request(req).block_task().await {
        Ok(r) => r,
        Err(e) => {
            fail(format!("could not copy the thread: {e}"));
            return None;
        }
    };
    let id = r.session_id;
    // The key first: what the agent sends while the mode changes belongs to the fork.
    shared.state().keys.insert(id.0.to_string(), f.key.clone());
    if f.read_only
        && let Err(why) = read_only(cx, shared, &id, r.modes.as_ref()).await
    {
        close_session(cx, id.clone(), can.close).await;
        shared.state().keys.remove(&*id.0);
        refuse(why);
        return None;
    }
    shared.state().forks.insert(f.key.clone());
    shared.options(&id, &r.config_options.unwrap_or_default());
    shared.emit(Event::Session {
        key: f.key.clone(),
        id: id.0.to_string(),
        resumed: false,
    });
    start.started(shared, &f.key);
    Some(id)
}

/// Fork as `f` asks and keep the fork as the session of its key; a session that the key had before
/// is closed (ASIDE-1).
pub(super) async fn adopt(
    cx: &ConnectionTo<Agent>,
    shared: &Arc<Shared>,
    sessions: &mut HashMap<String, SessionId>,
    can: Can<'_>,
    f: Fork,
) {
    let (key, close) = (f.key.clone(), can.close);
    let Some(id) = fork(cx, shared, can, f).await else {
        return;
    };
    if let Some(old) = sessions.insert(key, id) {
        close_session(cx, old.clone(), close).await;
        shared.forget(&old);
    }
}

/// A command that would give a fork key a new session, which could change files: any command for a
/// fork that is gone, and a model change of a fork.
pub(super) fn refuses(shared: &Shared, sessions: &HashMap<String, SessionId>, cmd: &Cmd) -> bool {
    let (Cmd::Prompt { key, .. } | Cmd::Open { key, .. } | Cmd::Model { key, .. }) = cmd else {
        return false;
    };
    shared.state().forks.contains(key)
        && (!sessions.contains_key(key) || matches!(cmd, Cmd::Model { .. }))
}

/// A command for a fork that is gone: it does not open a new session, which could change files.
pub(super) fn gone(shared: &Shared, key: &str) {
    shared.emit(Event::Error {
        key: Some(key.to_string()),
        text: "a side chat or a fork keeps the session of its fork; open a new one".into(),
    });
}

/// Put the fork `id` into the read-only mode of the agent; why not, when the agent has none or
/// refuses it. While it is read-only, zendo answers no to each of its permission requests
/// (ASIDE-2).
async fn read_only(
    cx: &ConnectionTo<Agent>,
    shared: &Shared,
    id: &SessionId,
    modes: Option<&SessionModeState>,
) -> Result<(), &'static str> {
    let Some(mode) = read_only_mode(modes) else {
        return Err("this agent has no read-only mode, so it has no side chats");
    };
    // Marked first: a permission that comes while the mode changes gets no.
    shared.state().read_only.insert(id.0.to_string());
    match cx
        .send_request(SetSessionModeRequest::new(id.clone(), mode))
        .block_task()
        .await
    {
        Ok(_) => Ok(()),
        Err(_) => Err("this agent refused its read-only mode, so it has no side chats"),
    }
}

#[cfg(test)]
#[path = "fork_tests.rs"]
mod tests;
