//! The background processes of the agent and of the Claude Code sessions (docs/zendo/background.md,
//! ADR 0016): zendo finds them in its own process tree, shows them, stops one, and asks at quit.
use super::{App, Cmd, Commands, Duration, Instant, Item, SESSIONS, Sub, Thread, session_key};
use crate::core::app::{events, info as app_info, new, side_info};
pub use crate::core::background::{Background, Bg, ran};
use crate::core::background::{Group, Msg as BgMsg, Out as BgOut};
use crate::core::{agent, agent_log, transcript};
use crate::session::TERMINALS;

/// A process that starts this soon after a step belongs to that step.
const SLACK: Duration = Duration::from_secs(2);

/// After the start of the last command step, the scans go on this long: a command shows in the
/// background only after its step, and the step of a Claude Code session can come when it ended
/// (BG-1, ADR 0023).
const SCAN_AFTER: Duration = Duration::from_secs(10);

/// True while zendo shall read its process tree: a command step of `threads` runs or started less
/// than `SCAN_AFTER` ago, or the background line is not `empty` (ADR 0023).
fn scan_wanted<'a>(
    threads: impl IntoIterator<Item = &'a Thread>,
    empty: bool,
    now: Instant,
) -> bool {
    let recent = |t: &Thread| {
        exec_step(t, now, false).is_some_and(|s| now.saturating_duration_since(s) < SCAN_AFTER)
    };
    !empty
        || threads
            .into_iter()
            .any(|t| exec_step(t, now, true).is_some() || recent(t))
}

/// The start of the newest step of `t` that runs commands and started before `at` (with slack);
/// `running` keeps only the steps that have not ended.
fn exec_step(t: &Thread, at: Instant, running: bool) -> Option<Instant> {
    t.items.command_before(at + SLACK, running)
}

/// The runtime scans the process tree once a second, only while a command can have gone to
/// the background (ADR 0023): the subscription exists then, with the groups of the list.
pub(crate) fn background_sub(app: &App) -> Option<Sub> {
    let empty = app.bg.list().is_empty();
    let wanted = scan_wanted(app.agent.threads().values(), empty, app.now.instant);
    wanted.then(|| Sub::Procs(app.bg.list().iter().map(|b| b.pgid).collect()))
}

/// The processes of the terminals of the user: their subtrees hold no background process.
fn terminals(app: &App) -> Vec<u32> {
    let slots = SESSIONS..SESSIONS + TERMINALS;
    slots.filter_map(|n| app.agent.cli().pid(n)).collect()
}

/// The background processes asked to place the new groups of a scan. The root finds the thread
/// of each, a rule across the background and the agent (COMP-9); a command that a step runs now
/// is not in the background yet.
fn place(app: &mut App, cmds: &mut Commands, groups: Vec<Group>) {
    let mut found = Vec::new();
    for g in groups {
        let key = owner(app, g.under, g.started);
        let thread = app.agent.threads().get(&key);
        if thread.and_then(|t| exec_step(t, g.started, true)).is_none() {
            found.push(Bg {
                pgid: g.pgid,
                label: g.label,
                started: g.started,
                key,
                stopping: None,
            });
        }
    }
    background_msg(app, cmds, BgMsg::Found(found));
}

/// A message of the background processes, at the time of the step. True when the quit may go
/// on, or a key answered the question of the quit (BG-4).
pub(crate) fn background_msg(app: &mut App, cmds: &mut Commands, msg: BgMsg) -> bool {
    let mut goes = false;
    let terminals = terminals(app);
    for out in app.bg.update(msg, app.now.instant, &terminals) {
        match out {
            // The runtime writes the signal into `.zendo/agent.log` (BG-3, BG-9).
            BgOut::Do(ask) => cmds.push(Cmd::Background(ask)),
            BgOut::Place(groups) => place(app, cmds, groups),
            BgOut::Info { key, text } => info(app, cmds, key, text),
            BgOut::Flash(text) => app_info::flash(app, text),
            // The log of the start owns the failures of the log file: it shows one in a run, after
            // the line that shows, so a refusal of the same stop stays in sight (BG-3, FAIL-1,
            // COMMAND-8, COMP-7).
            BgOut::LogFailed(failure) => {
                new::agent_log_msg(app, cmds, agent_log::Msg::Failed(failure))
            }
            BgOut::MayQuit(may) => {
                app.quit &= may;
                goes = may;
            }
            BgOut::Quit => (app.quit, goes) = (true, true),
        }
    }
    goes
}

/// A line of the background processes in the chat of the thread `key` (BG-7, BG-8).
fn info(app: &mut App, cmds: &mut Commands, key: String, text: String) {
    let now = app.now.instant;
    let item = transcript::Msg::Item {
        key,
        item: Item::Info(text),
        now,
    };
    events::agent_msg(app, cmds, agent::Msg::Transcript(item));
}

/// The thread of a process: the Claude Code session that it runs under, or the agent session
/// whose last command step started before it.
fn owner(app: &App, under: u32, started: Instant) -> String {
    if let Some(n) = (0..SESSIONS).find(|n| app.agent.cli().pid(*n) == Some(under)) {
        return session_key(n);
    }
    let step = |k: &String| {
        app.agent
            .threads()
            .get(k)
            .and_then(|t| exec_step(t, started, false))
    };
    (0..SESSIONS)
        .map(session_key)
        .filter_map(|k| step(&k).map(|s| (k, s)))
        .max_by_key(|(_, s)| *s)
        .map_or_else(|| side_info::thread_key(app), |(k, _)| k)
}

#[cfg(test)]
#[path = "background_app_tests.rs"]
mod tests;
