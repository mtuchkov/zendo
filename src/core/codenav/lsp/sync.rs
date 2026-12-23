//! The documents of the servers and their requests: a server has the text of zendo of the file of
//! its language that the note pane holds (LSP-17), and the answer of a request goes to the parent
//! only when it is the latest one of its kind (TICKET-2).
use super::{
    Answer, Held, Instant, Key, Lsp, LspCmd, Other, Out, Path, PathBuf, Run, Server, State, Want,
    client,
};
use crate::core::shared::lsp;

/// The ticket of the client for the request `number` of the kind `want`: the kinds have their own
/// tickets, and the client of a server has one set.
fn code(want: Want, number: u64) -> u64 {
    number * Want::ALL.len() as u64 + want.index() as u64
}

/// The kind of the request of the ticket `ticket` of the client.
fn want_of(ticket: u64) -> Want {
    Want::ALL[(ticket % Want::ALL.len() as u64) as usize]
}

impl Lsp {
    /// The server of the file `path`: the one of its language in the checkout that holds it, else
    /// in the active checkout, as for a file of a crate outside the repository.
    pub(super) fn key_of(&self, path: &Path) -> Option<Key> {
        let lang = lsp::language_of(path, &self.langs)?;
        let holder = self
            .looked
            .keys()
            .filter(|c| path.starts_with(c))
            .max_by_key(|c| c.components().count());
        let checkout = holder.or(self.active.as_ref())?.clone();
        let key = Key {
            checkout,
            language: lang.name.clone(),
        };
        self.servers.contains_key(&key).then_some(key)
    }

    /// The server of `path` runs and lacks the text of the version `version`: the parent gives the
    /// text with the next step (LSP-17).
    pub fn wants_text(&self, path: &Path, version: u64) -> bool {
        let server = self.key_of(path).and_then(|k| self.servers.get(&k));
        server.is_some_and(|s| synced(s) && s.opened.get(path) != Some(&version))
    }

    /// The server of the document of the note pane has it, once the server took its first event:
    /// it opens with its text and changes with it, and each other document closes, also the held
    /// one on a server that is not its own any more (LSP-17).
    pub(super) fn sync_docs(&mut self, held: Option<&Held>, out: &mut Vec<Out>) {
        // Only the server of the held file keeps it: the server of a file changes when the
        // checkout that holds it gets its own.
        let own = held.and_then(|h| self.key_of(&h.path));
        let kept = |key: &Key, p: &PathBuf| {
            held.is_some_and(|h| &h.path == p) && own.as_ref() == Some(key)
        };
        let opened = self
            .servers
            .iter()
            .filter(|(_, s)| synced(s))
            .flat_map(|(key, s)| s.opened.keys().map(move |path| (key, s.start, path)));
        let gone: Vec<(Run, PathBuf)> = opened
            .filter(|(key, _, path)| !kept(key, path))
            .map(|(key, start, path)| {
                (
                    Run {
                        key: key.clone(),
                        start,
                    },
                    path.clone(),
                )
            })
            .collect();
        for (run, path) in gone {
            if let Some(server) = self.servers.get_mut(&run.key) {
                server.opened.remove(&path);
            }
            out.push(Out::Do(LspCmd::Send(run, client::Cmd::Close { path })));
        }
        let Some((held, text)) = held.and_then(|h| h.text.clone().map(|t| (h, t))) else {
            return;
        };
        let Some(key) = self.key_of(&held.path) else {
            return;
        };
        let Some(server) = self.servers.get_mut(&key).filter(|s| synced(s)) else {
            return;
        };
        let path = held.path.clone();
        let cmd = match server.opened.insert(path.clone(), held.version) {
            None => client::Cmd::Open { path, text },
            Some(v) if v != held.version => client::Cmd::Change { path, text },
            Some(_) => return,
        };
        out.push(Out::Do(LspCmd::Send(
            Run {
                key,
                start: server.start,
            },
            cmd,
        )));
    }

    /// A request of the kind `want` about `path` goes to its server, while the server runs and
    /// took its first event; the request of the same kind that waits is cancelled (TICKET-6,
    /// NAV-7). `cmd` makes the command of the client from its ticket and the path.
    pub(super) fn ask(
        &mut self,
        want: Want,
        path: PathBuf,
        at: Instant,
        cmd: impl FnOnce(u64, PathBuf) -> client::Cmd,
        out: &mut Vec<Out>,
    ) {
        let Some(key) = self
            .key_of(&path)
            .filter(|k| self.servers.get(k).is_some_and(synced))
        else {
            return;
        };
        let (ticket, old) = self.latest_mut(want).start();
        if let Some(old) = old.map(|t| code(want, t.number())) {
            self.cancel(old, out);
        }
        let ticket = code(want, ticket.number());
        let Some(server) = self.servers.get_mut(&key) else {
            return;
        };
        server.asks.insert(ticket, at);
        server.used = at;
        let start = server.start;
        let indexing = server.first.holds().then(|| self.name(&key));
        out.push(Out::Do(LspCmd::Send(Run { key, start }, cmd(ticket, path))));
        out.push(Out::Asked { indexing });
    }

    /// A request at no place, to the server of `path`: the calls of an item, the symbols of the
    /// project, or the semantic tokens of the file (NAV-29, NAV-33, FILES-120).
    pub(super) fn other(&mut self, path: PathBuf, other: Other, at: Instant, out: &mut Vec<Out>) {
        match other {
            Other::Calls { item, outgoing } => self.ask(
                Want::Places,
                path,
                at,
                |ticket, _| client::Cmd::Calls {
                    ticket,
                    item,
                    outgoing,
                },
                out,
            ),
            Other::Symbols { query, deps } => self.ask(
                Want::Symbols,
                path,
                at,
                |ticket, _| client::Cmd::Symbols {
                    ticket,
                    query,
                    deps,
                },
                out,
            ),
            Other::Tokens => self.ask(
                Want::Tokens,
                path,
                at,
                |ticket, path| client::Cmd::Tokens { ticket, path },
                out,
            ),
        }
    }

    /// The request of the kind `want` that waits is not wanted any more: its server forgets it,
    /// and a late answer to it changes nothing (NAV-7, TICKET-7).
    pub(super) fn cancel_ask(&mut self, want: Want, out: &mut Vec<Out>) {
        if let Some(old) = self.latest_mut(want).cancel() {
            self.cancel(code(want, old.number()), out);
        }
    }

    /// The server of the file `path` runs and took its first event: navigation in the file asks it
    /// (NAV-1, LSP-3).
    pub fn serves(&self, path: &Path) -> bool {
        self.key_of(path)
            .and_then(|k| self.servers.get(&k))
            .is_some_and(synced)
    }

    /// The server of the file `path` runs and its first indexing is not on: a hover asks it
    /// (NAV-15, NAV-40).
    pub fn ready(&self, path: &Path) -> bool {
        self.key_of(path)
            .and_then(|k| self.servers.get(&k))
            .is_some_and(|s| synced(s) && !s.first.holds())
    }

    /// The name of the server of the file `path` while it is in its first indexing: the list of the
    /// Symbols tab says so (NAV-35).
    pub(super) fn indexing_of(&self, path: &Path) -> Option<String> {
        self.key_of(path)
            .filter(|k| self.servers.get(k).is_some_and(|s| s.first.holds()))
            .map(|k| self.name(&k))
    }

    /// The request `ticket` is not wanted any more: its server forgets it.
    fn cancel(&mut self, ticket: u64, out: &mut Vec<Out>) {
        let Some((key, server)) = self
            .servers
            .iter_mut()
            .find(|(_, s)| s.asks.contains_key(&ticket))
        else {
            return;
        };
        server.asks.remove(&ticket);
        out.push(Out::Do(LspCmd::Send(
            Run {
                key: key.clone(),
                start: server.start,
            },
            client::Cmd::Cancel { ticket },
        )));
    }

    /// The answer of the request `ticket` of the server of `key`: it goes to the parent when it is
    /// the latest request of its kind (TICKET-1).
    pub(super) fn answered(&mut self, key: &Key, ticket: u64, answer: Answer, out: &mut Vec<Out>) {
        if let Some(server) = self.servers.get_mut(key) {
            server.asks.remove(&ticket);
        }
        let want = want_of(ticket);
        let latest = self.latest_mut(want);
        let Some(waits) = latest
            .waiting()
            .filter(|t| code(want, t.number()) == ticket)
        else {
            return;
        };
        latest.resolve(waits, ());
        out.push(Out::Answered(want, answer));
    }
}

/// The server took its first event: the runtime runs it, and the documents can go to it.
fn synced(server: &Server) -> bool {
    matches!(server.state, State::Ready | State::Reading { .. })
}

#[cfg(test)]
#[path = "sync_tests.rs"]
mod tests;
