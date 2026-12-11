//! The client of a language server (ADR 0037): it starts the program of an entry of `[lsp]` in a
//! checkout, talks JSON-RPC over its standard input and output on a task of tokio, and turns the
//! answers into zendo types. The runtime gives it plain commands (`Cmd`) and gets plain events
//! (`Event`); no JSON leaves `lsp`.
//!
//! Lines count from 0 and columns are chars of the line, as in a text of zendo; the client
//! converts them to the position encoding of the server with the text that zendo gave (`Open`,
//! `Change`), else with the file on disk. An answer counts in the text of its file at the request,
//! and reads the other files of its places from disk, on a thread for blocking work, once per
//! answer; a file on disk that changed since the server read it can give a column that is off. A
//! file that zendo gave always converts with its text. While a read of a mount that does not answer
//! still runs, every file that zendo did not give degrades, also on the local disk: its places keep
//! the columns of the server, and a request in it sends its column in chars; the session can wait
//! once up to 10 s for such a mount (`disk.rs`).
//!
//! What the caller keeps itself:
//! - No request has a time limit: the core times its tickets and sends `Cancel`, and treats a
//!   server that answers none as failed (LSP-16).
//! - `Ended` comes with no last `Progress`: the core resets the progress that it shows.
//! - A hover or tokens may come as `Answer::Failed`, as a server says `ContentModified` while it
//!   reads the code; the core drops it quietly (NAV-15).
//! - `Ended` comes after the server and the programs that it started are gone; a dropped handle
//!   stops the server as `Stop` does, and the end of the runtime ends its process group.

use std::path::PathBuf;
use std::time::Duration;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

pub use super::answers::Place;
pub use super::progress::Progress;
pub use super::symbols::{Access, CallItem, Occurrence, Symbol};
pub use super::tokens::Token;

/// What a server needs to start.
#[derive(Clone, Debug)]
pub struct Start {
    /// The name of the entry of `[lsp]`, as `rust`: the language id of the files.
    pub language: String,
    /// The program of the server and its arguments.
    pub command: Vec<String>,
    /// The checkout: the folder of the program, and the root of the code.
    pub root: PathBuf,
    pub limits: Limits,
    /// The `initializationOptions` of `initialize` (LSP-23).
    pub options: Option<crate::lsp::Options>,
}

/// The times that the client waits for a server.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// For the answer to `initialize`.
    pub initialize: Duration,
    /// For the answer to `shutdown`, then for the end of the process after `exit`.
    pub stop: Duration,
}

impl Default for Limits {
    fn default() -> Self {
        Limits { initialize: Duration::from_secs(60), stop: Duration::from_secs(2) }
    }
}

/// A request at the place of a name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Definition,
    TypeDefinition,
    Implementation,
    /// The uses of the name, with its declaration.
    References,
    Hover,
    /// The occurrences of the name in its file (NAV-28).
    Highlights,
    /// The functions that call the function (NAV-29): its item first, then its calls.
    Callers,
    /// The functions that the function calls (NAV-29).
    Callees,
}

impl Kind {
    pub(super) fn method(self) -> &'static str {
        match self {
            Kind::Definition => "textDocument/definition",
            Kind::TypeDefinition => "textDocument/typeDefinition",
            Kind::Implementation => "textDocument/implementation",
            Kind::References => "textDocument/references",
            Kind::Hover => "textDocument/hover",
            Kind::Highlights => "textDocument/documentHighlight",
            Kind::Callers | Kind::Callees => "textDocument/prepareCallHierarchy",
        }
    }
}

/// A command of the runtime to a server. The commands that come before the server is ready wait
/// for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// zendo shows the file with this text (`didOpen`; an open file gets a `didChange`).
    Open { path: PathBuf, text: String },
    /// The text of the file changed: the whole text (`didChange`, LSP-17; a file that is not open
    /// gets a `didOpen`).
    Change { path: PathBuf, text: String },
    /// zendo shows the file no more (`didClose`).
    Close { path: PathBuf },
    /// A request at the char `column` of the line `line` of a file; its answer comes with
    /// `ticket`.
    Ask { ticket: u64, kind: Kind, path: PathBuf, line: usize, column: usize },
    /// The semantic tokens of a file.
    Tokens { ticket: u64, path: PathBuf },
    /// The calls of the function of a call item that an answer gave: the functions that it calls
    /// where `outgoing`, else those that call it (NAV-33).
    Calls { ticket: u64, item: CallItem, outgoing: bool },
    /// The symbols of the project whose name matches `query`, with those of the dependencies where
    /// `deps` (NAV-29, NAV-37).
    Symbols { ticket: u64, query: String, deps: bool },
    /// The request of `ticket` is not wanted any more: the server is told, and a late answer is
    /// dropped.
    Cancel { ticket: u64 },
    /// `shutdown`, then `exit`, then the end of the process by force after `Limits::stop`.
    Stop,
}

/// The answer to a request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    /// The places of a definition, a type, the implementations or the uses; none: no place.
    Places(Vec<Place>),
    /// The markdown of a hover; none: nothing to show.
    Hover(Option<String>),
    /// The lines of the comments of documentation of a file, from its semantic tokens (FILES-119):
    /// the runtime keeps no token.
    Comments(Vec<std::ops::Range<usize>>),
    /// The occurrences of a name in its file (NAV-28).
    Occurrences(Vec<Occurrence>),
    /// The callers, the callees or the symbols of the project (NAV-29); none: no symbol.
    Symbols(Vec<Symbol>),
    /// The server answered with an error.
    Failed(String),
}

/// Why a server ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    /// zendo stopped it: `Cmd::Stop`, or the handle went.
    Stopped,
    /// The program is not there.
    Missing(String),
    /// The program did not start, ended, broke its pipe, refused or did not answer `initialize`;
    /// the text says what happened, with the last line of its standard error.
    Failed(String),
}

/// An event of a server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// The server answered `initialize`, with its position encoding.
    Ready { encoding: super::position::Encoding },
    /// The progress of the server changed: it reads the code while a work is open (NAV-4).
    Progress(Progress),
    Answer { ticket: u64, answer: Answer },
    /// The server ended; the requests that wait get no answer. The last event of a server.
    Ended { reason: End },
}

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
    super::session::end_all();
}

/// Starts the server of `start` on a task of tokio: its events come on the receiver. Needs a
/// runtime of tokio.
pub fn start(start: Start) -> (Server, UnboundedReceiver<Event>) {
    let (tx, rx) = unbounded_channel();
    let (events, out) = unbounded_channel();
    tokio::spawn(super::session::run(start, rx, events));
    (Server { tx }, out)
}
