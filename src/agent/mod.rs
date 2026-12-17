//! The Claude side, over the Agent Client Protocol (ACP).
//!
//! `zendo` starts an ACP agent process (by default the Claude Code adapter)
//! and talks to it on a background task. The UI sends `Cmd`s and gets `Event`s.

mod acp;
pub mod api;
mod fork;
mod model;
mod sessions;
mod settings;
mod questions;
mod tool_events;

use acp::{Shared, kind_name, run};
use sessions::{close_session, model_session, open_session};

use agent_client_protocol::schema::ProtocolVersion;
use agent_client_protocol::v1::schema::{
    CancelNotification, CloseSessionRequest, ContentBlock, InitializeRequest, LoadSessionRequest, NewSessionRequest,
    PermissionOptionKind, PromptRequest, RequestPermissionOutcome, RequestPermissionRequest,
    RequestPermissionResponse, SelectedPermissionOutcome, SessionId, SessionNotification,
    SessionUpdate, TextContent, AvailableCommandsUpdate, SessionConfigOption, SetSessionConfigOptionRequest, AvailableCommandInput, ToolCallContent, ToolKind, ImageContent, ResourceLink,
};
use agent_client_protocol::{AcpAgent, Agent, Client};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Write;
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use crate::core::shared::agent::{Attachment, Choice, Cmd, Command, DiffView, Event, ToolInfo, ToolState, image_mime};
use crate::text::select;
use std::fs;

/// The content blocks of a prompt: the text, then each attachment. An image goes as an image when
/// the agent takes images, else as a link to its file, like any other file.
fn blocks(text: String, attach: &[Attachment], can_image: bool) -> Vec<ContentBlock> {
    let mut out = vec![ContentBlock::Text(TextContent::new(text))];
    for a in attach {
        let p = a.path();
        let name = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        if let (Attachment::Image(_), true, Some(mime)) = (a, can_image, image_mime(p))
            && let Ok(bytes) = fs::read(p)
        {
            out.push(ContentBlock::Image(ImageContent::new(select::base64(&bytes), mime)));
            continue;
        }
        out.push(ContentBlock::ResourceLink(ResourceLink::new(name, format!("file://{}", p.display()))));
    }
    out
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

pub fn spawn(command: String, env: BTreeMap<String, String>, cwd: PathBuf, log: Option<PathBuf>) -> (AgentHandle, UnboundedReceiver<Event>) {
    let (tx, rx) = unbounded_channel();
    let (etx, erx) = unbounded_channel();
    let shared = Arc::new(Shared {
        events: etx,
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
    });
    tokio::spawn(async move {
        let s = shared.clone();
        let text = match run(command, env, cwd, log, rx, shared).await {
            Ok(()) => "agent stopped".to_string(),
            Err(e) => format!("agent stopped: {e}"),
        };
        s.emit(Event::Exited { text });
    });
    (AgentHandle { tx }, erx)
}
