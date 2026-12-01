//! The background processes of the agent and of the Claude Code sessions (docs/zendo/background.md,
//! ADR 0016): zendo finds them in its own process tree, shows them, stops one, and asks at quit.
use super::*;
use crate::core::background::{Msg as BgMsg, Out as BgOut};
pub use crate::core::background::{Background, Bg, ran};
use crate::procs::{self, Proc};

/// A process that starts this soon after a step belongs to that step.
const SLACK: Duration = Duration::from_secs(2);

/// After the start of the last command step, the scans go on this long: a command shows in the
/// background only after its step, and the step of a Claude Code session can come when it ended
/// (BG-1, ADR 0023).
const SCAN_AFTER: Duration = Duration::from_secs(10);

/// True while zendo shall read its process tree: a command step of `threads` runs or started less
/// than `SCAN_AFTER` ago, or the background line is not `empty` (ADR 0023).
fn scan_wanted<'a>(threads: impl IntoIterator<Item = &'a Thread>, empty: bool, now: Instant) -> bool {
    let recent = |t: &Thread| exec_step(t, now, false).is_some_and(|s| now.saturating_duration_since(s) < SCAN_AFTER);
    !empty || threads.into_iter().any(|t| exec_step(t, now, true).is_some() || recent(t))
}


/// The start of the newest step of `t` that runs commands and started before `at` (with slack);
/// `running` keeps only the steps that have not ended.
fn exec_step(t: &Thread, at: Instant, running: bool) -> Option<Instant> {
    t.items
        .iter()
        .filter_map(|it| if let Item::Tools { uses, .. } = it { Some(uses) } else { None })
        .flatten()
        .filter(|u| u.kind == "execute" && !(running && u.state.ended()))
        .filter_map(|u| u.started)
        .filter(|s| *s <= at + SLACK)
        .max()
}

impl App {
    /// The runtime scans the process tree once a second, only while a command can have gone to
    /// the background (ADR 0023): the subscription exists then, with the groups of the list.
    pub(crate) fn background_sub(&self) -> Option<Sub> {
        let wanted = scan_wanted(self.agent.threads.values(), self.bg.list.is_empty(), self.now.instant);
        wanted.then(|| Sub::Procs(self.bg.list.iter().map(|b| b.pgid).collect()))
    }

    /// A scan of the process tree came: `me` is the process of zendo, `exist` are the groups of
    /// the list that are still there. The parent finds the thread of each new group; a command
    /// that a step runs now is not in the background yet.
    pub(crate) fn on_procs(&mut self, me: u32, procs: &[Proc], exist: &[u32]) {
        let terminals: Vec<u32> = (SESSIONS..SESSIONS + crate::session::TERMINALS).filter_map(|n| self.agent.cli.pid(n)).collect();
        let now = self.now.instant;
        let mut found = Vec::new();
        for g in procs::groups(procs, me, &terminals) {
            let started = now.checked_sub(Duration::from_secs(g.secs)).unwrap_or(now);
            let key = owner(self, g.under, started);
            if self.agent.threads.get(&key).and_then(|t| exec_step(t, started, true)).is_none() {
                found.push(Bg { pgid: g.pgid, label: g.label, started, key, stopping: None });
            }
        }
        self.background_msg(BgMsg::Scanned { found, procs: procs.to_vec(), exist: exist.to_vec(), at: now });
    }

    /// A message of the background processes. True when the quit may go on, or a key answered
    /// the question of the quit (BG-4).
    pub(crate) fn background_msg(&mut self, msg: BgMsg) -> bool {
        let mut goes = false;
        for out in self.bg.update(msg) {
            match out {
                // The runtime writes the signal into `.zendo/agent.log` (BG-3, BG-9).
                BgOut::Signal { pgid, force, label } => self.out.push(Cmd::StopGroup { pgid, force, label }),
                BgOut::Info { key, text } => crate::app::events::agent_msg(self, crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::Item { key, item: Item::Info(text), now: self.now.instant })),
                BgOut::Flash(text) => self.flash(text),
                BgOut::MayQuit(may) => {
                    self.quit &= may;
                    goes = may;
                }
                BgOut::Quit => (self.quit, goes) = (true, true),
            }
        }
        goes
    }
}

/// The thread of a process: the Claude Code session that it runs under, or the agent session
/// whose last command step started before it.
fn owner(app: &App, under: u32, started: Instant) -> String {
    if let Some(n) = (0..SESSIONS).find(|n| app.agent.cli.pid(*n) == Some(under)) {
        return session_key(n);
    }
    (0..SESSIONS)
        .map(session_key)
        .filter_map(|k| app.agent.threads.get(&k).and_then(|t| exec_step(t, started, false)).map(|s| (k, s)))
        .max_by_key(|(_, s)| *s)
        .map_or_else(|| app.key(), |(k, _)| k)
}

#[cfg(test)]
#[path = "background_app_tests.rs"]
mod tests;
