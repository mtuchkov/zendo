//! A small ACP agent for trying zendo without Claude.
//!
//! It reads the note named in the prompt, streams a short answer and
//! proposes one edit to that note through a permission request.
//! Say "shell" in the prompt to make it ask for a shell command instead, and "delete the note" or
//! "rename the note" to make it change the note with no question; "change the note quietly" puts
//! its line into the note and tells no tool call.

mod files;
mod forks;
mod tasks;
mod threads;
mod turn;

use agent_client_protocol::v1::ConnectionTo;
use agent_client_protocol::v1::schema::{
    AgentCapabilities, AvailableCommand, AvailableCommandInput, AvailableCommandsUpdate,
    CloseSessionRequest, CloseSessionResponse, ContentBlock, ContentChunk, Diff,
    ForkSessionRequest, Implementation, InitializeRequest, InitializeResponse, LoadSessionRequest,
    LoadSessionResponse, NewSessionRequest, NewSessionResponse, PermissionOption,
    PermissionOptionKind, PromptCapabilities, PromptRequest, PromptResponse,
    RequestPermissionOutcome, RequestPermissionRequest, SessionCapabilities,
    SessionCloseCapabilities, SessionConfigOption, SessionConfigOptionCategory,
    SessionConfigSelectOption, SessionForkCapabilities, SessionId, SessionNotification,
    SessionUpdate, SetSessionConfigOptionRequest, SetSessionConfigOptionResponse,
    SetSessionModeRequest, StopReason, TextContent, ToolCall, ToolCallContent, ToolCallStatus,
    ToolCallUpdate, ToolCallUpdateFields, ToolKind, UnstructuredCommandInput,
};
use agent_client_protocol::{Agent, Client, Result, Stdio};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use std::{env, fs, process};
use tokio::time;
use turn::turn;

static NEXT: AtomicU64 = AtomicU64::new(1);

type Cx = ConnectionTo<Client>;

fn say(cx: &Cx, sid: &SessionId, text: &str) -> Result<()> {
    cx.send_notification(SessionNotification::new(
        sid.clone(),
        SessionUpdate::AgentMessageChunk(ContentChunk::new(ContentBlock::Text(TextContent::new(
            text,
        )))),
    ))
}

async fn stream(cx: &Cx, sid: &SessionId, text: &str) -> Result<()> {
    for word in text.split_inclusive(' ') {
        say(cx, sid, word)?;
        time::sleep(Duration::from_millis(25)).await;
    }
    Ok(())
}

/// The slash commands of the mock agent.
fn commands(cx: &Cx, sid: &SessionId) -> Result<()> {
    let list = vec![
        AvailableCommand::new("review", "review the note").input(
            AvailableCommandInput::Unstructured(UnstructuredCommandInput::new("what to look at")),
        ),
        AvailableCommand::new("compact", "make the thread short"),
        AvailableCommand::new("new", "the new of the agent"),
    ];
    cx.send_notification(SessionNotification::new(
        sid.clone(),
        SessionUpdate::AvailableCommandsUpdate(AvailableCommandsUpdate::new(list)),
    ))
}

fn prompt_text(p: &PromptRequest) -> String {
    p.prompt
        .iter()
        .filter_map(|b| match b {
            ContentBlock::Text(t) => Some(t.text.clone()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Insert one EARS line after the last bullet, or at the end.
fn propose(old: &str) -> String {
    // For demos and screenshots: ZENDO_MOCK_LINE is the line that the mock agent proposes.
    let custom = env::var("ZENDO_MOCK_LINE").ok();
    let line = custom.as_deref().unwrap_or("- WHEN the mock agent proposes a change, zendo shall show it as a diff before it writes the file.");
    let mut lines: Vec<&str> = old.lines().collect();
    let at = lines
        .iter()
        .rposition(|l| l.trim_start().starts_with("- "))
        .map(|i| i + 1)
        .unwrap_or(lines.len());
    lines.insert(at, line);
    let mut out = lines.join("\n");
    if old.ends_with('\n') {
        out.push('\n');
    }
    out
}

/// The settings of each session that zendo set, by session and setting: the model (NAMES-12) and
/// the effort (AGENTSET-1).
static SETTINGS: Mutex<BTreeMap<(String, String), String>> = Mutex::new(BTreeMap::new());

/// The setting `config` of session `sid` that zendo set, if any.
pub(crate) fn setting_of(sid: &str, config: &str) -> Option<String> {
    SETTINGS
        .lock()
        .unwrap()
        .get(&(sid.to_string(), config.to_string()))
        .cloned()
}

/// The model that zendo set for session `sid`, if any.
pub(crate) fn model_of(sid: &str) -> Option<String> {
    setting_of(sid, "model")
}

/// The settings of the mock agent, with their values for session `sid`: the models `default` and
/// `mock-light` (and `mock-broken`, which it refuses), and the efforts `low`, `medium` and `high` of
/// `reasoning_effort`, as Codex has them. It lists no command for them.
fn settings(sid: &str) -> Vec<SessionConfigOption> {
    let models = vec![
        SessionConfigSelectOption::new("default", "Default"),
        SessionConfigSelectOption::new("mock-light", "Light"),
        SessionConfigSelectOption::new("mock-broken", "Broken"),
    ];
    let efforts = ["low", "medium", "high"]
        .map(|e| SessionConfigSelectOption::new(e, format!("{}{}", e[..1].to_uppercase(), &e[1..])))
        .to_vec();
    let model = model_of(sid).unwrap_or_else(|| "default".into());
    let effort = setting_of(sid, "reasoning_effort").unwrap_or_else(|| "medium".into());
    vec![
        SessionConfigOption::select("model", "Model", model, models)
            .category(SessionConfigOptionCategory::Model),
        SessionConfigOption::select("reasoning_effort", "Reasoning effort", effort, efforts)
            .category(SessionConfigOptionCategory::ThoughtLevel),
    ]
}

/// Set a setting of a session; the model `mock-broken` is refused (AGENTSET-4).
fn set_setting(req: SetSessionConfigOptionRequest) -> Result<SetSessionConfigOptionResponse> {
    let value = serde_json::to_value(&req.value)
        .ok()
        .and_then(|v| v["value"].as_str().map(str::to_string))
        .unwrap_or_default();
    let sid = req.session_id.0.to_string();
    if value == "mock-broken" {
        return Err(agent_client_protocol::Error::invalid_params());
    }
    SETTINGS
        .lock()
        .unwrap()
        .insert((sid.clone(), req.config_id.0.to_string()), value);
    Ok(SetSessionConfigOptionResponse::new(settings(&sid)))
}

/// The answer to the handshake: the mock agent loads sessions, takes images, closes sessions, and
/// forks them unless the tests turn it off.
fn initialized(init: InitializeRequest) -> InitializeResponse {
    let sessions = SessionCapabilities::new().close(SessionCloseCapabilities::new());
    let sessions = if forks::can_fork() {
        sessions.fork(SessionForkCapabilities::new())
    } else {
        sessions
    };
    let caps = AgentCapabilities::new()
        .load_session(true)
        .prompt_capabilities(PromptCapabilities::new().image(true))
        .session_capabilities(sessions);
    InitializeResponse::new(init.protocol_version)
        .agent_capabilities(caps)
        .agent_info(Implementation::new(
            "zendo-mock-agent",
            env!("CARGO_PKG_VERSION"),
        ))
}

/// A new session, which the mock agent remembers with its folder.
fn new_session(req: &NewSessionRequest) -> NewSessionResponse {
    // For the tests of SESSIONS-21: the MCP servers that zendo gave the session.
    let _ = fs::write(
        req.cwd.join(".zendo/mock-mcp.json"),
        serde_json::to_string(&req.mcp_servers).unwrap_or_default(),
    );
    let id = format!(
        "mock-{}",
        process::id() as u64 * 1000 + NEXT.fetch_add(1, Ordering::Relaxed)
    );
    forks::remember(&id, &req.cwd);
    NewSessionResponse::new(id.clone())
        .modes(forks::modes())
        .config_options(settings(&id))
}

/// A loaded session: the mock agent remembers it with its folder and replays its thread (the kept
/// one, else one fixed question and answer) and its slash commands.
fn load_session(cx: &Cx, req: &LoadSessionRequest) -> Result<LoadSessionResponse> {
    let sid = &req.session_id;
    forks::remember(&sid.0, &req.cwd);
    if !threads::replay(cx, sid)? {
        cx.send_notification(SessionNotification::new(
            sid.clone(),
            SessionUpdate::UserMessageChunk(ContentChunk::new(ContentBlock::Text(
                TextContent::new("(earlier question)"),
            ))),
        ))?;
        say(cx, sid, "(earlier answer, replayed by the mock agent)")?;
    }
    commands(cx, sid)?;
    Ok(LoadSessionResponse::new()
        .modes(forks::modes())
        .config_options(settings(&sid.0)))
}

#[tokio::main]
async fn main() -> Result<()> {
    Agent
        .v1()
        .name("zendo-mock-agent")
        .on_receive_request(
            async move |init: InitializeRequest, responder, _cx| {
                responder.respond(initialized(init))
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_request(
            async move |req: NewSessionRequest, responder, cx: Cx| {
                let session = new_session(&req);
                let sid = session.session_id.clone();
                responder.respond(session)?;
                commands(&cx, &sid)
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_request(
            async move |req: SetSessionConfigOptionRequest, responder, _cx: Cx| {
                responder.respond_with_result(set_setting(req))
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_request(
            async move |req: LoadSessionRequest, responder, cx: Cx| {
                let session = load_session(&cx, &req)?;
                responder.respond(session)
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_request(
            async move |req: CloseSessionRequest, responder, _cx: Cx| {
                forks::closed(&req.session_id.0);
                responder.respond(CloseSessionResponse::new())
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_request(
            async move |req: ForkSessionRequest, responder, _cx: Cx| {
                responder.respond_with_result(forks::fork(req))
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_request(
            async move |req: SetSessionModeRequest, responder, _cx: Cx| {
                responder.respond_with_result(forks::set_mode(req))
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_request(
            async move |req: PromptRequest, responder, cx: Cx| {
                forks::record_prompt(&req.session_id.0, &prompt_text(&req));
                forks::last_prompt(&req.session_id.0, &prompt_text(&req));
                threads::record(&req.session_id.0, &prompt_text(&req));
                let cx2 = cx.clone();
                cx.spawn(async move {
                    match turn(cx2, req).await {
                        Ok(stop) => responder.respond(PromptResponse::new(stop)),
                        Err(e) => responder.respond_with_error(e),
                    }
                })
            },
            agent_client_protocol::on_receive_request!(),
        )
        .connect_to(Stdio::new())
        .await
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
