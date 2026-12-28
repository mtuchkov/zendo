//! The Claude side, over the Agent Client Protocol (ACP).
//!
//! `zendo` starts an ACP agent process (by default the Claude Code adapter)
//! and talks to it on a background task. The UI sends `Cmd`s and gets `Event`s.

mod acp;
pub mod api;
mod conn;
mod fork;
mod model;
mod questions;
mod sessions;
mod settings;
mod state;
mod steer;
mod tool_events;

use acp::{kind_name, run};
use conn::Conn;
use sessions::{close_session, model_session, open_session};
use state::Shared;

use crate::core::shared::agent::{
    Attachment, Choice, Cmd, Command, DiffView, Event, SteerText, ToolInfo, ToolState, image_mime,
};
use crate::text::osc52;
use agent_client_protocol::schema::ProtocolVersion;
use agent_client_protocol::v1::ConnectionTo;
use agent_client_protocol::v1::schema::{
    AvailableCommandInput, AvailableCommandsUpdate, CancelNotification, CloseSessionRequest,
    ContentBlock, ImageContent, InitializeRequest, LoadSessionRequest, NewSessionRequest,
    PermissionOptionKind, PromptRequest, RequestPermissionOutcome, RequestPermissionRequest,
    RequestPermissionResponse, ResourceLink, SelectedPermissionOutcome, SessionConfigOption,
    SessionId, SessionNotification, SessionUpdate, SetSessionConfigOptionRequest, TextContent,
    ToolCallContent, ToolKind,
};
use agent_client_protocol::{AcpAgent, Agent, Client};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

/// The content blocks of a prompt: the text, then each attachment. An image goes as an image when
/// the agent takes images, else as a link to its file, like any other file.
fn blocks(text: String, attach: &[Attachment], can_image: bool) -> Vec<ContentBlock> {
    let mut out = vec![ContentBlock::Text(TextContent::new(text))];
    for a in attach {
        let p = a.path();
        let name = p
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if let (Attachment::Image(_), true, Some(mime)) = (a, can_image, image_mime(p))
            && let Ok(bytes) = fs::read(p)
        {
            out.push(ContentBlock::Image(ImageContent::new(
                osc52::base64(&bytes),
                mime,
            )));
            continue;
        }
        out.push(ContentBlock::ResourceLink(ResourceLink::new(
            name,
            format!("file://{}", p.display()),
        )));
    }
    out
}

/// The connection: the handshake, then the commands of zendo until it closes.
async fn serve(
    cx: ConnectionTo<Agent>,
    shared: Arc<Shared>,
    mut cmds: UnboundedReceiver<Cmd>,
    cwd: PathBuf,
) -> Result<(), agent_client_protocol::Error> {
    let mut conn = Conn::open(cx, shared, cwd).await?;
    loop {
        let cmd = tokio::select! {
            c = cmds.recv() => match c { Some(c) => c, None => return Ok(()) },
            _ = conn.cx.terminated() => return Ok(()),
        };
        apply(&mut conn, cmd).await?;
    }
}

/// A command of zendo on the connection.
async fn apply(conn: &mut Conn, cmd: Cmd) -> Result<(), agent_client_protocol::Error> {
    match cmd {
        Cmd::Prompt { ref key, .. } | Cmd::Open { ref key, .. } | Cmd::Model { ref key, .. }
            if fork::refuses(&conn.shared, &conn.sessions, &cmd) =>
        {
            fork::gone(&conn.shared, key)
        }
        Cmd::Prompt {
            key,
            known,
            text,
            attach,
            ..
        } => {
            let id = conn.session(&key, known).await?;
            match conn.shared.intercept(&id, &text) {
                Some(action) => settings::run(&conn.cx, &conn.shared, key, id, action)?,
                None => conn.turn(
                    key,
                    PromptRequest::new(id, blocks(text, &attach, conn.caps.image)),
                )?,
            }
        }
        Cmd::Open { key, known } => conn.open_thread(key, known).await?,
        Cmd::Answer { request, option } => {
            // Taken out first: the answer runs with no lock held.
            let answer = conn.shared.state().answers.remove(&request);
            if let Some((_, answer)) = answer {
                answer(option);
            }
        }
        Cmd::Reply { request, picks } => {
            let reply = conn.shared.state().replies.remove(&request);
            if let Some((_, reply)) = reply {
                reply(picks);
            }
        }
        Cmd::Cancel { key } => conn.cancel(&key)?,
        Cmd::Forget { key } => conn.forget(&key).await,
        Cmd::Fork {
            key,
            from,
            servers_of,
            read_only,
            ticket,
        } => {
            conn.fork(fork::Fork {
                key,
                from,
                servers_of,
                read_only,
                ticket,
            })
            .await
        }
        Cmd::Model { key, model } => conn.model(key, &model).await?,
        Cmd::Steer {
            key,
            ticket,
            priority,
            zendo,
            prompt,
        } => {
            let image = conn.caps.image;
            let to_blocks = |t: &SteerText| blocks(t.text.clone(), &t.attach, image);
            steer::steer(conn, key, ticket, |session| {
                steer::params_of(session, priority, zendo.as_ref(), &prompt, to_blocks)
            });
        }
    }
    Ok(())
}

pub struct AgentHandle {
    tx: UnboundedSender<Cmd>,
}

impl AgentHandle {
    pub fn send(&self, cmd: Cmd) {
        let _ = self.tx.send(cmd);
    }

    /// A handle whose commands go to the test that holds the receiver.
    #[cfg(test)]
    pub(crate) fn fake() -> (Self, UnboundedReceiver<Cmd>) {
        let (tx, rx) = unbounded_channel();
        (AgentHandle { tx }, rx)
    }
}

type Answer = Box<dyn FnOnce(Option<String>) + Send>;

pub fn spawn(
    command: String,
    env: BTreeMap<String, String>,
    cwd: PathBuf,
    log: Option<PathBuf>,
) -> (AgentHandle, UnboundedReceiver<Event>) {
    let (tx, rx) = unbounded_channel();
    let (etx, erx) = unbounded_channel();
    let shared = Arc::new(Shared::new(etx));
    tokio::spawn(async move {
        let s = shared.clone();
        let to_serve = shared.clone();
        let text = match run(command, env, log, shared, async move |cx| {
            serve(cx, to_serve, rx, cwd).await
        })
        .await
        {
            Ok(()) => "agent stopped".to_string(),
            Err(e) => format!("agent stopped: {e}"),
        };
        s.emit(Event::Exited { text });
    });
    (AgentHandle { tx }, erx)
}
