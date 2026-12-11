//! The connection to a language server that runs (ADR 0037): it queues the messages of zendo for
//! the writer of the session, keeps the texts that zendo gave and the requests that wait, answers
//! the requests of the server, and turns its answers and its progress into events. It never waits
//! for the server: a server that reads no more input fills the queue, not the loop of the session,
//! and a newer change of a file takes the place of one that waits (`Queue`).
//!
//! For the columns of a place, it reads the files of the disk that zendo did not give through
//! `Disk`: a file that it cannot read in time gives no text, and the place keeps the column of the
//! server.

use super::answers::{files, hover_text, places};
use super::client::{Answer, Cmd, Event, Kind};
use super::messages::{self, Incoming, kind_of, notification, request};
use super::position::{Encoding, to_server, uri};
use super::progress::Works;
use super::tokens::{Legend, decode};
use super::wire::{Item, frame};
use serde_json::{Value, json};
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::mpsc::UnboundedSender;

use super::disk::Disk;
use super::queue::{Queue, What};

/// What the answer of a request becomes.
enum Want {
    Places,
    Hover,
    Tokens(PathBuf),
}

/// A request that waits: its ticket, what its answer becomes, and the text of its file when the
/// request went, if zendo gave it, so that its answer counts in that text.
struct Pending {
    ticket: u64,
    want: Want,
    text: Option<(PathBuf, Arc<str>)>,
}

/// The broken messages that a failure names: the last few.
const BAD: usize = 3;

/// The texts of files, by their paths.
type Texts = HashMap<PathBuf, Arc<str>>;

pub(super) struct Conn {
    /// The frames for the writer of the session.
    queue: Queue,
    /// The reads of the files that zendo did not give.
    disk: Disk,
    events: UnboundedSender<Event>,
    language: String,
    root: PathBuf,
    next: u64,
    pending: HashMap<u64, Pending>,
    /// The id of the request of each ticket that waits.
    tickets: HashMap<u64, u64>,
    /// The version and the text of each file that zendo gave.
    docs: HashMap<PathBuf, (u64, Arc<str>)>,
    pub encoding: Encoding,
    pub legend: Legend,
    works: Works,
    /// The number of the broken messages of the server, and the last few.
    pub bad: (usize, VecDeque<String>),
}

impl Conn {
    pub fn new(queue: Queue, events: UnboundedSender<Event>, language: String, root: PathBuf) -> Conn {
        let (pending, tickets, docs) = (HashMap::new(), HashMap::new(), HashMap::new());
        let (encoding, legend, works, bad) = (Encoding::default(), Legend::default(), Works::default(), (0, VecDeque::new()));
        Conn { queue, disk: Disk::default(), events, language, root, next: 1, pending, tickets, docs, encoding, legend, works, bad }
    }

    pub fn emit(&self, event: Event) {
        let _ = self.events.send(event);
    }

    /// Queues a message about the file `about`; an error after the close, or when the writer
    /// ended: the input of the server broke.
    fn write(&self, message: &Value, about: Option<&Path>) -> std::io::Result<()> {
        let what = match (message["method"].as_str(), message["id"].as_u64()) {
            (Some("textDocument/didChange"), _) => What::Change,
            (Some(_), Some(id)) => What::Request(id),
            _ => What::Other,
        };
        self.queue.push(about, what, frame(message))
    }

    /// Queues the request `method` about the file `about`; its id.
    fn call_about(&mut self, method: &str, params: Value, about: Option<&Path>) -> std::io::Result<u64> {
        let id = self.next;
        self.next += 1;
        self.write(&request(id, method, params), about).map(|()| id)
    }

    /// Queues the request `method`; its id.
    pub fn call(&mut self, method: &str, params: Value) -> std::io::Result<u64> {
        self.call_about(method, params, None)
    }

    pub fn notify(&self, method: &str, params: Value) -> std::io::Result<()> {
        self.write(&notification(method, params), None)
    }

    /// Ends the queue: the writer writes what it has, then closes the input of the server.
    pub fn close(&mut self) {
        self.queue.close();
    }

    /// A command of zendo; `Stop` is the session's own.
    pub async fn command(&mut self, cmd: Cmd) -> std::io::Result<()> {
        match cmd {
            Cmd::Open { path, text } | Cmd::Change { path, text } => self.sync(path, text),
            Cmd::Close { path } => match self.docs.remove(&path) {
                Some(_) => self.write(&notification("textDocument/didClose", json!({"textDocument": {"uri": uri(&path)}})), Some(&path)),
                None => Ok(()),
            },
            Cmd::Ask { ticket, kind, path, line, column } => {
                let text = match self.docs.get(&path) {
                    Some((_, text)) => Some(text.clone()),
                    None => self.disk.request(&path).await,
                };
                let text = text.as_deref().and_then(|t| t.lines().nth(line));
                let character = text.map_or(column as u32, |text| to_server(text, column, self.encoding));
                let mut params = messages::at(&path, line, character);
                if kind == Kind::References {
                    params["context"] = json!({"includeDeclaration": true});
                }
                let want = if kind == Kind::Hover { Want::Hover } else { Want::Places };
                self.track(ticket, want, &path, (kind.method(), params))
            }
            Cmd::Tokens { ticket, path } => {
                let params = json!({"textDocument": {"uri": uri(&path)}});
                self.track(ticket, Want::Tokens(path.clone()), &path, ("textDocument/semanticTokens/full", params))
            }
            Cmd::Cancel { ticket } => self.cancel(ticket),
            Cmd::Stop => Ok(()),
        }
    }

    /// The text of a file: `didOpen` for a new file, else `didChange` with the whole text and the
    /// next version (LSP-17).
    fn sync(&mut self, path: PathBuf, text: String) -> std::io::Result<()> {
        let version = self.docs.get(&path).map(|(v, _)| v + 1);
        let (method, params) = match version {
            Some(v) => ("textDocument/didChange", json!({"textDocument": {"uri": uri(&path), "version": v}, "contentChanges": [{"text": text}]})),
            None => ("textDocument/didOpen", json!({"textDocument": {"uri": uri(&path), "languageId": self.language, "version": 1, "text": text}})),
        };
        self.write(&notification(method, params), Some(&path))?;
        self.docs.insert(path, (version.unwrap_or(1), Arc::from(text)));
        Ok(())
    }

    /// Sends a request for `ticket`; a request of the same ticket that waits is cancelled first.
    fn track(&mut self, ticket: u64, want: Want, path: &Path, (method, params): (&str, Value)) -> std::io::Result<()> {
        self.cancel(ticket)?;
        let id = self.call_about(method, params, Some(path))?;
        let text = self.docs.get(path).map(|(_, text)| (path.to_path_buf(), text.clone()));
        self.pending.insert(id, Pending { ticket, want, text });
        self.tickets.insert(ticket, id);
        Ok(())
    }

    /// The request of `ticket` is not wanted: it leaves the queue while it waits there, else the
    /// server gets `$/cancelRequest`; a late answer is dropped.
    fn cancel(&mut self, ticket: u64) -> std::io::Result<()> {
        let Some(id) = self.tickets.remove(&ticket) else { return Ok(()) };
        self.pending.remove(&id);
        if self.queue.remove(id) {
            return Ok(());
        }
        self.notify("$/cancelRequest", json!({"id": id}))
    }

    /// A message of the server: a request gets its answer, `$/progress` gives the progress, and the
    /// answer to a request that waits gives its event. A broken message is counted and skipped.
    pub async fn incoming(&mut self, item: Item) -> std::io::Result<()> {
        let m = match item {
            Ok(m) => m,
            Err(e) => {
                self.broken(e);
                return Ok(());
            }
        };
        match kind_of(&m) {
            Incoming::Request => return self.write(&messages::reply(&m["id"], m["method"].as_str().unwrap_or_default(), &m["params"], &self.root), None),
            Incoming::Notification if m["method"] == "$/progress" => {
                if let Some(progress) = self.works.apply(&m["params"]) {
                    self.emit(Event::Progress(progress));
                }
            }
            Incoming::Notification => {}
            Incoming::Answer(id) => self.answered(id, &m).await,
            Incoming::Other => self.broken(format!("a message that is no request, notification or answer: {m}")),
        }
        Ok(())
    }

    fn broken(&mut self, what: String) {
        self.bad.0 += 1;
        self.bad.1.push_back(what);
        if self.bad.1.len() > BAD {
            self.bad.1.pop_front();
        }
    }

    async fn answered(&mut self, id: u64, m: &Value) {
        let Some(Pending { ticket, want, text }) = self.pending.remove(&id) else { return };
        if self.tickets.get(&ticket) == Some(&id) {
            self.tickets.remove(&ticket);
        }
        let result = &m["result"];
        let needed = match (&want, m.get("error")) {
            (Want::Places, None) => files(result),
            (Want::Tokens(path), None) => vec![path.clone()],
            _ => Vec::new(),
        };
        let needed = needed.into_iter().filter(|p| text.as_ref().is_none_or(|(own, _)| own != p)).collect();
        let mut texts = self.texts(needed).await;
        texts.extend(text);
        let lines: HashMap<&Path, Vec<&str>> = texts.iter().map(|(p, t)| (p.as_path(), t.lines().collect())).collect();
        let line = |path: &Path, k: usize| lines.get(path).and_then(|l| l.get(k)).map(|l| l.to_string());
        let answer = match (m.get("error"), want) {
            (Some(e), _) => Answer::Failed(e["message"].as_str().unwrap_or("an error without a message").to_string()),
            (None, Want::Places) => Answer::Places(places(result, self.encoding, &line)),
            (None, Want::Hover) => Answer::Hover(hover_text(result)),
            (None, Want::Tokens(path)) => {
                let data: Vec<u32> = result["data"].as_array().into_iter().flatten().filter_map(|n| n.as_u64()).map(|n| n as u32).collect();
                Answer::Tokens(decode(&data, &self.legend, self.encoding, &|k| line(&path, k)))
            }
        };
        self.emit(Event::Answer { ticket, answer });
    }

    /// The texts of `paths` as zendo has them: the text that zendo gave, else the file on disk, as
    /// `Disk` reads it.
    async fn texts(&self, paths: Vec<PathBuf>) -> Texts {
        let (given, disk): (Vec<PathBuf>, Vec<PathBuf>) = paths.into_iter().partition(|p| self.docs.contains_key(p));
        let mut out: Texts = given.into_iter().filter_map(|p| self.docs.get(&p).map(|(_, t)| (p.clone(), t.clone()))).collect();
        out.extend(self.disk.answer(disk).await);
        out
    }
}

#[cfg(test)]
#[path = "conn_tests.rs"]
mod tests;
