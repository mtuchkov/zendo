//! The life of the servers: which ones run after a step, their events, their failures and their
//! new starts (LSP-3, LSP-15, LSP-16, LSP-19, LSP-20, LSP-21).
use super::{
    AGAIN_AFTER, Answer, BTreeMap, ENOUGH_MEMORY, First, IDLE, Instant, Key, Lsp, LspCmd,
    MEASURE_EVERY, MOST_ENOUGH, MOST_SHORT, NO_ANSWER, Out, Run, Seen, Server, State, client,
    server_name,
};
use std::mem;

/// Why a server failed.
pub(super) enum Why {
    Missing(String),
    Failed(String),
    /// A request had no answer in `NO_ANSWER`.
    Silent,
}

impl Lsp {
    /// The end of a step: the servers follow what the parent sees and the time.
    pub(super) fn follow(&mut self, seen: Seen, out: &mut Vec<Out>) {
        let now = seen.now;
        self.servers
            .values_mut()
            .for_each(|s| s.first = s.first.at(now));
        // LSP-19: no look and no server outside the location that the user trusts.
        self.active = seen
            .active
            .filter(|a| seen.allowed && a.starts_with(&seen.root));
        if !seen.allowed {
            let all: Vec<Key> = self.servers.keys().cloned().collect();
            all.iter()
                .for_each(|key| self.stop(key, "the folder is not trusted", out));
            return;
        }
        self.look(out);
        self.measure(now, out);
        self.want_active(now);
        self.time_out(now, out);
        // A server that failed now starts again in the same step, the first time at once.
        self.start_again(now);
        self.stop_idle(now, out);
        self.keep_most(out);
        self.sync_docs(seen.held.as_ref(), out);
    }

    /// The first time a checkout is active, the runtime looks for its languages.
    fn look(&mut self, out: &mut Vec<Out>) {
        let Some(active) = self.active.clone().filter(|a| !self.looked.contains_key(a)) else {
            return;
        };
        self.looked.insert(active.clone(), None);
        // A language with no folder on can never be on (LSP-3): the runtime looks for no file of it.
        let langs = self
            .langs
            .iter()
            .filter(|l| !l.on.is_empty())
            .cloned()
            .collect();
        out.push(Out::Do(LspCmd::Look {
            checkout: active,
            langs,
        }));
    }

    /// Each language that is on and found in the active checkout has its server (LSP-20, LSP-21);
    /// a server of the active checkout is in use while it is active (LSP-15).
    fn want_active(&mut self, now: Instant) {
        let Some(active) = self.active.clone() else {
            return;
        };
        let names = self
            .looked
            .get(&active)
            .cloned()
            .flatten()
            .unwrap_or_default();
        for language in names {
            let key = Key {
                checkout: active.clone(),
                language,
            };
            match self.servers.get_mut(&key) {
                Some(server) => server.used = now,
                None => self.begin(key, now),
            }
        }
    }

    /// A new start of the server of `key`.
    fn begin(&mut self, key: Key, now: Instant) {
        let count = self.counts.entry(key.clone()).or_default();
        count.starts += 1;
        let server = Server {
            start: count.starts,
            state: State::Starting,
            used: now,
            opened: BTreeMap::new(),
            asks: BTreeMap::new(),
            heard: now,
            first: First::Before,
        };
        self.servers.insert(key, server);
    }

    /// A failed server whose time came starts again (LSP-16).
    fn start_again(&mut self, now: Instant) {
        let due: Vec<(Key, Instant)> = self
            .servers
            .iter()
            .filter_map(|(k, s)| match s.state {
                State::Failed { next, .. } if next <= now => Some((k.clone(), s.used)),
                _ => None,
            })
            .collect();
        due.into_iter()
            .for_each(|(key, used)| self.begin(key, used));
    }

    /// A server with a request that has no answer for `NO_ANSWER` does not answer: it stops, and
    /// counts as failed (LSP-16).
    fn time_out(&mut self, now: Instant, out: &mut Vec<Out>) {
        let silent: Vec<Key> = self
            .servers
            .iter()
            .filter(|(_, s)| s.silent_at().is_some_and(|at| now >= at))
            .map(|(k, _)| k.clone())
            .collect();
        for key in silent {
            if let Some(run) = self.run_of(&key) {
                out.push(Out::Do(LspCmd::Send(run, client::Cmd::Stop)));
            }
            self.fail(&key, Why::Silent, now, out);
        }
    }

    /// A server of another checkout with no request for `IDLE` stops (LSP-15).
    fn stop_idle(&mut self, now: Instant, out: &mut Vec<Out>) {
        if self.enough_memory() {
            return;
        }
        let idle: Vec<Key> = self
            .servers
            .iter()
            .filter(|(k, s)| Some(&k.checkout) != self.active.as_ref() && now >= s.used + IDLE)
            .map(|(k, _)| k.clone())
            .collect();
        idle.iter()
            .for_each(|key| self.stop(key, "no request for some minutes", out));
    }

    /// While a server of another checkout runs, the core asks for the free memory at most once in
    /// `MEASURE_EVERY` (LSP-15).
    fn measure(&mut self, now: Instant, out: &mut Vec<Out>) {
        let due = self.measured.is_none_or(|m| now >= m + MEASURE_EVERY);
        if due && self.other_runs() {
            self.measured = Some(now);
            out.push(Out::Do(LspCmd::Memory));
        }
    }

    /// A server of a checkout other than the active one runs.
    pub(super) fn other_runs(&self) -> bool {
        self.servers
            .keys()
            .any(|k| Some(&k.checkout) != self.active.as_ref())
    }

    /// The free memory is enough (LSP-15): unknown counts as short.
    pub(super) fn enough_memory(&self) -> bool {
        self.memory.is_some_and(|m| m >= ENOUGH_MEMORY)
    }

    /// The server of `key` goes, and the requests that wait for it get a failed answer (TICKET-2).
    fn stop(&mut self, key: &Key, why: &str, out: &mut Vec<Out>) {
        let Some(server) = self.servers.remove(key) else {
            return;
        };
        for ticket in server.asks.into_keys() {
            self.answered(
                key,
                ticket,
                Answer::Failed(format!("the server stopped: {why}")),
                out,
            );
        }
    }

    /// While more servers run than the free memory allows, `MOST_ENOUGH` or `MOST_SHORT`, the
    /// server of another checkout that was used the longest time ago stops; the servers of the
    /// active checkout stay (LSP-15).
    fn keep_most(&mut self, out: &mut Vec<Out>) {
        let runs = |s: &Server| !matches!(s.state, State::Failed { .. });
        let most = if self.enough_memory() {
            MOST_ENOUGH
        } else {
            MOST_SHORT
        };
        while self.servers.values().filter(|s| runs(s)).count() > most {
            let other = self
                .servers
                .iter()
                .filter(|(k, s)| runs(s) && Some(&k.checkout) != self.active.as_ref())
                .min_by_key(|(_, s)| s.used)
                .map(|(k, _)| k.clone());
            let Some(key) = other else { return };
            self.stop(&key, "too many servers run", out);
        }
    }

    /// The start of the server of `key` that runs now.
    pub(super) fn run_of(&self, key: &Key) -> Option<Run> {
        self.servers.get(key).map(|s| Run {
            key: key.clone(),
            start: s.start,
        })
    }

    /// An event of the server of the start `run`; the events of an earlier start, and of a server
    /// that failed or stopped, do not count.
    pub(super) fn event(
        &mut self,
        run: Run,
        event: client::Event,
        at: Instant,
        out: &mut Vec<Out>,
    ) {
        let current = self
            .servers
            .get(&run.key)
            .is_some_and(|s| s.start == run.start && !matches!(s.state, State::Failed { .. }));
        if !current {
            return;
        }
        match event {
            client::Event::Ready { .. } => self.set_state(&run.key, |s| {
                if matches!(s, State::Starting) {
                    State::Ready
                } else {
                    s
                }
            }),
            client::Event::Progress(p) => self.progress(&run.key, p, at),
            client::Event::Answer { ticket, answer } => {
                self.answered(&run.key, ticket, answer, out)
            }
            client::Event::Ended {
                reason: client::End::Stopped,
            } => self.stop(&run.key, "zendo stopped it", out),
            client::Event::Ended {
                reason: client::End::Missing(why),
            } => self.fail(&run.key, Why::Missing(why), at, out),
            client::Event::Ended {
                reason: client::End::Failed(why),
            } => self.fail(&run.key, Why::Failed(why), at, out),
        }
    }

    fn set_state(&mut self, key: &Key, change: impl FnOnce(State) -> State) {
        if let Some(server) = self.servers.get_mut(key) {
            server.state = change(mem::replace(&mut server.state, State::Off));
        }
    }

    /// The server reads the code while a work is open, and is ready when none is (NAV-4); the
    /// works from its first one are its first indexing (NAV-40, NAV-50).
    fn progress(&mut self, key: &Key, p: client::Progress, at: Instant) {
        if let Some(server) = self.servers.get_mut(key) {
            server.first = server.first.after(p.reading(), at);
            if p.reading() {
                server.heard = at;
            }
        }
        self.set_state(key, |s| match (s, p.reading()) {
            (State::Reading { since, .. }, true) => State::Reading {
                title: p.title,
                percent: p.percent,
                since,
            },
            (_, true) => State::Reading {
                title: p.title,
                percent: p.percent,
                since: at,
            },
            (State::Reading { .. }, false) => State::Ready,
            (s, false) => s,
        });
    }

    /// The server of `key` failed: it starts again at once the first time, then `AGAIN_AFTER`
    /// after each next failure, and the flash line says it once for its language (LSP-4, LSP-16).
    /// The request that waits for it gets a failed answer.
    pub(super) fn fail(&mut self, key: &Key, why: Why, now: Instant, out: &mut Vec<Out>) {
        let count = self.counts.entry(key.clone()).or_default();
        count.failures += 1;
        let next = if count.failures == 1 {
            now
        } else {
            now + AGAIN_AFTER
        };
        let reason = match &why {
            Why::Missing(w) | Why::Failed(w) => w.clone(),
            Why::Silent => format!("no answer in {} s", NO_ANSWER.as_secs()),
        };
        let Some(server) = self.servers.get_mut(key) else {
            return;
        };
        let asks = mem::take(&mut server.asks);
        server.opened.clear();
        // Its next start indexes again; meanwhile it reads no code (NAV-24, NAV-35).
        (server.state, server.first) = (
            State::Failed {
                reason: reason.clone(),
                next,
            },
            First::Before,
        );
        for ticket in asks.into_keys() {
            self.answered(key, ticket, Answer::Failed(reason.clone()), out);
        }
        if self.told.insert(key.language.clone()) {
            let name = self
                .lang(&key.language)
                .map(server_name)
                .unwrap_or_else(|| key.language.clone());
            out.push(Out::Say(said(&name, &key.language, &why)));
        }
    }
}

/// What the flash line says of a server that failed (LSP-4).
fn said(name: &str, language: &str, why: &Why) -> String {
    match why {
        Why::Missing(w) => {
            format!("{name} is missing, so code navigation of {language} is off: {w}")
        }
        Why::Failed(w) => format!(
            "{name} failed, so code navigation of {language} is off until it starts again: {w}"
        ),
        Why::Silent => format!(
            "{name} does not answer, so code navigation of {language} is off until it starts again"
        ),
    }
}

#[cfg(test)]
#[path = "life_tests.rs"]
mod tests;
