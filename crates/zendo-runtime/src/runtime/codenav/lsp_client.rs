//! The handles of the language servers of the runtime (ADR 0037): the start of the task of a
//! server on tokio, the handle that gives it commands, and the end of every server of the process.
//! The values that the core and the runtime pass, the commands and the events, are in
//! `crate::core::shared::lsp::client`; this module names tokio, so only the runtime names it (CORE-1).

use crate::core::shared::lsp::client::{Cmd, Event};
use crate::lsp::Start;
use crate::lsp::session;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

/// The handle of a server; when it goes, the server stops.
pub struct Server {
    tx: UnboundedSender<Cmd>,
}

impl Server {
    pub fn send(&self, cmd: Cmd) {
        let _ = self.tx.send(cmd);
    }
}

/// Ends the process group of each server of this process by force, at once: for an end of zendo
/// with no end of its runtime, whose drop would end them, as the start of a new version in its
/// place.
pub fn end_all() {
    session::end_all();
}

/// Starts the server of `start` on a task of tokio: its events come on the receiver. Needs a
/// runtime of tokio.
pub fn start(start: Start) -> (Server, UnboundedReceiver<Event>) {
    let (tx, rx) = unbounded_channel();
    let (events, out) = unbounded_channel();
    tokio::spawn(session::run(start, rx, events));
    (Server { tx }, out)
}
