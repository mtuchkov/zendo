//! The ACP connection: one background task that talks to the agent process.
use super::{
    AcpAgent, Agent, Answer, Arc, AtomicU64, AvailableCommandInput, AvailableCommandsUpdate,
    BTreeMap, Choice, Client, Command, ContentBlock, DiffView, Event, FromStr, HashMap, Mutex,
    Ordering, PathBuf, PermissionOptionKind, RequestPermissionOutcome, RequestPermissionRequest,
    RequestPermissionResponse, SelectedPermissionOutcome, SessionId, SessionNotification,
    SessionUpdate, ToolCallContent, ToolKind, UnboundedSender, Write,
};
use agent_client_protocol::v1::ConnectionTo;
use agent_client_protocol::v1::schema::{CreateElicitationRequest, PermissionOptionId};
use agent_client_protocol::{Responder, V1};
use std::collections::HashSet;
use std::fs::OpenOptions;

pub(super) struct Shared {
    pub(super) events: UnboundedSender<Event>,
    /// Session id → note key.
    pub(super) keys: Mutex<HashMap<String, String>>,
    /// The open permission requests of the agent: the thread key of each, and its answer.
    pub(super) answers: Mutex<HashMap<u64, (String, Answer)>>,
    /// The open questions of the agent: the thread key of each, and its reply (ACT-4).
    pub(super) replies: Mutex<HashMap<u64, (String, super::questions::Reply)>>,
    pub(super) next: AtomicU64,
    /// While a session is loading, its replayed messages carry this key.
    pub(super) loading: Mutex<Option<String>>,
    /// The slash commands that the agent listed.
    /// `None` until the agent sends its list.
    pub(super) commands: Mutex<Option<Vec<Command>>>,
    /// Session id → its settings of the model and of the effort (AGENTSET-1).
    pub(super) settings: Mutex<HashMap<String, Vec<super::settings::Setting>>>,
    /// The settings of the last session that the agent opened: zendo lists commands for them.
    pub(super) listed: Mutex<Vec<super::settings::Setting>>,
    /// The read-only forks, also closed ones: zendo answers no to each of their permissions (ASIDE-2).
    pub(super) read_only: Mutex<HashSet<String>>,
    /// The thread keys of forks: a fork that is gone never comes back as a new session (ASIDE-2).
    pub(super) forks: Mutex<HashSet<String>>,
}

impl Shared {
    /// The state of a connection whose events go to `events`, before the agent opens a session.
    pub(super) fn new(events: UnboundedSender<Event>) -> Self {
        Shared {
            events,
            keys: Mutex::new(HashMap::new()),
            answers: Mutex::new(HashMap::new()),
            replies: Mutex::new(HashMap::new()),
            next: AtomicU64::new(1),
            loading: Mutex::new(None),
            commands: Mutex::new(None),
            settings: Mutex::new(HashMap::new()),
            listed: Mutex::new(Vec::new()),
            read_only: Mutex::new(HashSet::new()),
            forks: Mutex::new(HashSet::new()),
        }
    }

    pub(super) fn key_of(&self, id: &SessionId) -> String {
        let id = id.0.to_string();
        if let Some(k) = self.keys.lock().unwrap().get(&id) {
            return k.clone();
        }
        self.loading.lock().unwrap().clone().unwrap_or(id)
    }
    pub(super) fn emit(&self, e: Event) {
        let _ = self.events.send(e);
    }
}

pub(super) fn kind_name(k: &ToolKind) -> String {
    format!("{k:?}").to_lowercase()
}

/// Start the agent `command` with the variables `env`, answer what it asks, and give the
/// connection to `serve` until it ends.
pub(super) async fn run(
    command: String,
    env: BTreeMap<String, String>,
    log: Option<PathBuf>,
    shared: Arc<Shared>,
    serve: impl AsyncFnOnce(ConnectionTo<Agent>) -> Result<(), agent_client_protocol::Error>,
) -> Result<(), agent_client_protocol::Error> {
    let mut agent = AcpAgent::new(AcpAgent::from_str(&command)?.into_config().envs(env));
    if let Some(path) = log {
        let file = Arc::new(Mutex::new(
            OpenOptions::new().create(true).append(true).open(path).ok(),
        ));
        agent = agent.with_debug(move |line, dir| {
            if let Some(f) = file.lock().unwrap().as_mut() {
                // The local time of each line dates a stuck turn.
                let _ = writeln!(
                    f,
                    "{} {dir:?} {line}",
                    chrono::Local::now().format("%Y-%m-%dT%H:%M:%S%.3f")
                );
            }
        });
    }
    let on_note = shared.clone();
    let on_ask = shared.clone();
    let on_form = shared.clone();
    Client
        .v1()
        .name("zendo")
        .on_receive_notification(
            async move |n: SessionNotification, _cx| {
                on_notification(&on_note, n);
                Ok(())
            },
            agent_client_protocol::on_receive_notification!(),
        )
        .on_receive_request(
            async move |req: RequestPermissionRequest, responder, _cx| {
                on_permission(&on_ask, req, responder)
            },
            agent_client_protocol::on_receive_request!(),
        )
        .on_receive_request(
            async move |req: CreateElicitationRequest, responder, _cx| {
                super::questions::ask(&on_form, req, move |r| drop(responder.respond(r)));
                Ok(())
            },
            agent_client_protocol::on_receive_request!(),
        )
        .connect_with(agent, serve)
        .await
}

/// A permission request of the agent: blocked at once, or an `Event::Permission` whose answer goes
/// back through `responder`.
fn on_permission(
    s: &Shared,
    req: RequestPermissionRequest,
    responder: Responder<RequestPermissionResponse, V1>,
) -> Result<(), agent_client_protocol::Error> {
    let key = s.key_of(&req.session_id);
    let f = &req.tool_call.fields;
    let title = f.title.clone().unwrap_or_else(|| "use a tool".into());
    // Policy: zendo never lets the agent run shell commands, nor a read-only fork
    // change anything (ASIDE-2).
    if matches!(f.kind, Some(ToolKind::Execute))
        || s.read_only.lock().unwrap().contains(&*req.session_id.0)
    {
        s.emit(Event::Blocked { key, title });
        return responder.respond(RequestPermissionResponse::new(outcome(reject_option(&req))));
    }
    let kind = f.kind.as_ref().map(kind_name).unwrap_or_default();
    let (diffs, choices) = (diffs_of(&req), choices_of(&req));
    let request = s.next.fetch_add(1, Ordering::Relaxed);
    let answer: Answer = Box::new(move |option: Option<String>| {
        let _ = responder.respond(RequestPermissionResponse::new(outcome(
            option.map(Into::into),
        )));
    });
    let entry = (key.clone(), answer);
    s.answers.lock().unwrap().insert(request, entry);
    s.emit(Event::Permission {
        key,
        request,
        title,
        kind,
        diffs,
        choices,
    });
    Ok(())
}

/// A session update: the text, thoughts and tool calls of a turn, or the replay of a loaded thread.
fn on_notification(s: &Shared, n: SessionNotification) {
    let key = s.key_of(&n.session_id);
    let replaying = s.loading.lock().unwrap().is_some();
    match n.update {
        SessionUpdate::AvailableCommandsUpdate(u) => return s.agent_commands(commands_of(u)),
        SessionUpdate::ConfigOptionUpdate(u) => return s.options(&n.session_id, &u.config_options),
        _ => {}
    }
    if replaying {
        let (user, block) = match n.update {
            SessionUpdate::UserMessageChunk(c) => (true, c.content),
            SessionUpdate::AgentMessageChunk(c) => (false, c.content),
            _ => return,
        };
        if let ContentBlock::Text(t) = block {
            s.emit(Event::Replay {
                key,
                user,
                text: t.text,
            });
        }
        return;
    }
    match n.update {
        SessionUpdate::AgentMessageChunk(c) => {
            if let ContentBlock::Text(t) = c.content {
                s.emit(Event::Text { key, text: t.text });
            }
        }
        SessionUpdate::UserMessageChunk(c) => {
            if let ContentBlock::Text(t) = c.content {
                s.emit(Event::UserText { key, text: t.text });
            }
        }
        SessionUpdate::AgentThoughtChunk(_) => s.emit(Event::Thought { key }),
        SessionUpdate::ToolCall(tc) => s.emit(super::tool_events::call(key, tc)),
        SessionUpdate::ToolCallUpdate(u) => s.emit(super::tool_events::update(key, u)),
        _ => {}
    }
}

fn commands_of(u: AvailableCommandsUpdate) -> Vec<Command> {
    u.available_commands
        .into_iter()
        .map(|c| Command {
            hint: c.input.map(|i| match i {
                AvailableCommandInput::Unstructured(x) => x.hint,
                _ => String::new(),
            }),
            name: c.name,
            description: c.description,
        })
        .collect()
}

fn outcome(option: Option<PermissionOptionId>) -> RequestPermissionOutcome {
    match option {
        Some(id) => RequestPermissionOutcome::Selected(SelectedPermissionOutcome::new(id)),
        None => RequestPermissionOutcome::Cancelled,
    }
}

/// The option that rejects the request, once or always.
fn reject_option(req: &RequestPermissionRequest) -> Option<PermissionOptionId> {
    [
        PermissionOptionKind::RejectOnce,
        PermissionOptionKind::RejectAlways,
    ]
    .iter()
    .find_map(|k| {
        req.options
            .iter()
            .find(|o| o.kind == *k)
            .map(|o| o.option_id.clone())
    })
}

fn diffs_of(req: &RequestPermissionRequest) -> Vec<DiffView> {
    let f = &req.tool_call.fields;
    f.content
        .iter()
        .flatten()
        .filter_map(|c| match c {
            ToolCallContent::Diff(d) => Some(DiffView {
                path: d.path.clone(),
                old: d.old_text.clone(),
                new: d.new_text.clone(),
            }),
            _ => None,
        })
        .collect()
}

fn choices_of(req: &RequestPermissionRequest) -> Vec<Choice> {
    req.options
        .iter()
        .map(|o| Choice {
            id: o.option_id.0.to_string(),
            name: o.name.clone(),
            allow: matches!(
                o.kind,
                PermissionOptionKind::AllowOnce | PermissionOptionKind::AllowAlways
            ),
            always: matches!(
                o.kind,
                PermissionOptionKind::AllowAlways | PermissionOptionKind::RejectAlways
            ),
        })
        .collect()
}
