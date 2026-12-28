//! The ACP connection: one background task that talks to the agent process.
use super::{
    AcpAgent, Agent, Answer, Arc, AvailableCommandInput, AvailableCommandsUpdate, BTreeMap, Choice,
    Client, Command, ContentBlock, DiffView, Event, FromStr, Mutex, Ordering, PathBuf,
    PermissionOptionKind, RequestPermissionOutcome, RequestPermissionRequest,
    RequestPermissionResponse, SelectedPermissionOutcome, SessionNotification, SessionUpdate,
    Shared, ToolCallContent, ToolKind, Write,
};
use agent_client_protocol::UntypedMessage;
use agent_client_protocol::v1::ConnectionTo;
use agent_client_protocol::v1::schema::{CreateElicitationRequest, PermissionOptionId, SessionId};
use agent_client_protocol::{Responder, V1};
use std::fs::OpenOptions;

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
    let on_ext = shared.clone();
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
        // An extension notification after the typed ones: a hand-over of the adapter of zendo
        // (INTER-6, ADR 0055).
        .on_receive_notification(
            async move |n: UntypedMessage, _cx| {
                on_extension(&on_ext, &n);
                Ok(())
            },
            agent_client_protocol::on_receive_notification!(),
        )
        .connect_with(agent, serve)
        .await
}

/// An extension notification of the agent: the hand-over of the adapter of zendo goes to the app;
/// zendo reads no other.
fn on_extension(s: &Shared, n: &UntypedMessage) {
    if n.method() != super::steer::HANDED_OVER {
        return;
    }
    if let Some((session, ids)) = super::steer::handed_over_in(n.params()) {
        let key = s.key_of(&SessionId::new(session));
        s.emit(Event::HandedOver { key, ids });
    }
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
    if matches!(f.kind, Some(ToolKind::Execute)) || s.state().read_only.contains(&*req.session_id.0)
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
    s.state().answers.insert(request, entry);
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
    let replaying = s.state().loading.is_some();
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
