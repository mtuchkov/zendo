//! The connection to the agent: the handshake, what the agent can do, and the session of each
//! thread key.
use super::steer;
use super::{
    Agent, Arc, Event, HashMap, InitializeRequest, PathBuf, PromptRequest, ProtocolVersion,
    SessionId, Shared, close_session, model_session, open_session,
};
use agent_client_protocol::v1::ConnectionTo;
use agent_client_protocol::v1::schema::{
    ClientCapabilities, ElicitationCapabilities, ElicitationFormCapabilities, PromptResponse,
    SubagentCapabilities,
};
use std::collections::hash_map;

type Error = agent_client_protocol::Error;

/// What the agent can do: whether it loads sessions, takes images, closes and forks sessions.
#[derive(Clone, Copy)]
pub(super) struct Caps {
    load: bool,
    pub(super) image: bool,
    close: bool,
    fork: bool,
}

/// A connection after its handshake: what the agent can do, and the session of each thread key.
pub(super) struct Conn {
    pub(super) cx: ConnectionTo<Agent>,
    pub(super) shared: Arc<Shared>,
    cwd: PathBuf,
    pub(super) caps: Caps,
    pub(super) sessions: HashMap<String, SessionId>,
}

impl Shared {
    /// The end of a turn, or its error, for the app.
    pub(super) fn end_turn(&self, key: String, end: Result<PromptResponse, Error>) {
        self.drop_waiting(&key);
        // The drop report of the adapter of zendo comes before the end (CLAUDE-75).
        let dropped = match &end {
            Ok(r) => steer::dropped_in(r.meta.as_ref()),
            Err(e) => steer::dropped_in_error(e.data.as_ref()),
        };
        if let Some(ids) = dropped {
            self.emit(Event::Dropped {
                key: key.clone(),
                ids,
            });
        }
        match end {
            Ok(r) => self.emit(Event::TurnEnd {
                key,
                stop: format!("{:?}", r.stop_reason).to_lowercase(),
            }),
            Err(e) => {
                self.emit(Event::Error {
                    key: Some(key.clone()),
                    text: e.to_string(),
                });
                self.emit(Event::TurnEnd {
                    key,
                    stop: "error".into(),
                });
            }
        }
    }

    /// What the agent `agent` can do, for the app.
    fn ready(&self, agent: String, caps: Caps) {
        self.emit(Event::Ready {
            agent,
            can_load: caps.load,
            can_image: caps.image,
            can_fork: caps.fork,
        });
    }
}

/// What zendo tells the agent that it can show: questions with choices, and the output and the exit
/// code of a command (ADR 0014, ACT-4, ACT-6); its sub-agents, so that a stop spares them
/// (CLAUDE-73, CLAUDE-77), and the hold of the adapter of zendo (CLAUDE-78, ADR 0055).
pub(super) fn capabilities() -> ClientCapabilities {
    let mut meta = serde_json::Map::new();
    meta.insert("terminal_output".into(), serde_json::Value::Bool(true));
    meta.insert("zendo".into(), serde_json::json!({ "steering": 1 }));
    let form = ElicitationCapabilities::new().form(ElicitationFormCapabilities::new());
    ClientCapabilities::new()
        .elicitation(form)
        .subagents(SubagentCapabilities::new())
        .meta(meta)
}

/// The handshake: what the agent can do, which the app gets in `Event::Ready`.
async fn handshake(cx: &ConnectionTo<Agent>, shared: &Shared) -> Result<Caps, Error> {
    let init = cx
        .send_request(
            InitializeRequest::new(ProtocolVersion::V1).client_capabilities(capabilities()),
        )
        .block_task()
        .await?;
    let (caps, sessions) = (
        &init.agent_capabilities,
        &init.agent_capabilities.session_capabilities,
    );
    let can = Caps {
        load: caps.load_session,
        image: caps.prompt_capabilities.image,
        close: sessions.close.is_some(),
        fork: sessions.fork.is_some(),
    };
    let name = init
        .agent_info
        .as_ref()
        .map(|i| i.name.clone())
        .unwrap_or_else(|| "agent".into());
    shared.ready(name, can);
    // What the agent announced about the messages during a turn, after `Ready` (CLAUDE-78).
    let (zendo, steers) = steer::steering_in(init.meta.as_ref());
    shared.emit(Event::Steering { zendo, steers });
    Ok(can)
}

impl Conn {
    /// The connection after the handshake on `cx`, with no session yet.
    pub(super) async fn open(
        cx: ConnectionTo<Agent>,
        shared: Arc<Shared>,
        cwd: PathBuf,
    ) -> Result<Self, Error> {
        let caps = handshake(&cx, &shared).await?;
        Ok(Conn {
            cx,
            shared,
            cwd,
            caps,
            sessions: HashMap::new(),
        })
    }

    /// The session of `key`, opened when it has none yet.
    pub(super) async fn session(
        &mut self,
        key: &str,
        known: Option<String>,
    ) -> Result<SessionId, Error> {
        if let Some(id) = self.sessions.get(key) {
            return Ok(id.clone());
        }
        let id = open_session(
            &self.cx,
            &self.shared,
            key,
            known,
            self.caps.load,
            &self.cwd,
        )
        .await?;
        self.sessions.insert(key.to_string(), id.clone());
        Ok(id)
    }

    /// Open the session of `key` before its first prompt, when it has none yet.
    pub(super) async fn open_thread(
        &mut self,
        key: String,
        known: Option<String>,
    ) -> Result<(), Error> {
        if let hash_map::Entry::Vacant(e) = self.sessions.entry(key) {
            let id = open_session(
                &self.cx,
                &self.shared,
                e.key(),
                known,
                self.caps.load,
                &self.cwd,
            )
            .await?;
            e.insert(id);
        }
        Ok(())
    }

    /// A turn runs beside the commands of zendo; its end, or its error, goes to the app.
    pub(super) fn turn(&self, key: String, req: PromptRequest) -> Result<(), Error> {
        let (cx, s) = (self.cx.clone(), self.shared.clone());
        self.cx.spawn(async move {
            s.end_turn(key, cx.send_request(req).block_task().await);
            Ok(())
        })
    }

    /// The turn of the thread `key` stops: what waits in it is answered as cancelled (ACT-4).
    pub(super) fn cancel(&self, key: &str) -> Result<(), Error> {
        let sent = match self.sessions.get(key) {
            Some(id) => self
                .cx
                .send_notification(super::CancelNotification::new(id.clone())),
            None => Ok(()),
        };
        self.shared.drop_waiting(key);
        sent
    }

    pub(super) async fn forget(&mut self, key: &str) {
        if let Some(old) = self.sessions.remove(key) {
            // Closed first: a read-only fork stays read-only until it is gone (ASIDE-2).
            close_session(&self.cx, old.clone(), self.caps.close).await;
            self.shared.forget(&old);
        }
    }

    pub(super) async fn fork(&mut self, fork: super::fork::Fork) {
        let can = super::fork::Can {
            fork: self.caps.fork,
            close: self.caps.close,
            cwd: &self.cwd,
        };
        super::fork::adopt(&self.cx, &self.shared, &mut self.sessions, can, fork).await;
    }

    /// A new session of `key` with the model `model`, in place of its old one.
    pub(super) async fn model(&mut self, key: String, model: &str) -> Result<(), Error> {
        let id = model_session(&self.cx, &self.shared, &key, model, &self.cwd).await?;
        if let Some(old) = self.sessions.insert(key, id) {
            self.shared.forget(&old);
            close_session(&self.cx, old, self.caps.close).await;
        }
        Ok(())
    }
}
