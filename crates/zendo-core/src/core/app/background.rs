//! The background processes of the agent and of the Claude Code sessions (docs/zendo/background.md,
//! ADR 0016): zendo finds them in its own process tree, shows them, stops one, and asks at quit.
use super::{App, Commands, Duration, Instant, SESSIONS, Sub, session_key};
use crate::core::agent;
use crate::core::agent::Out as AgentOut;
use crate::core::agent::Thread;
use crate::core::app::{events, info, side_info};
use crate::core::shared::agent::ProcessesOut as Said;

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
pub(in crate::core) fn background_sub(app: &App) -> Option<Sub> {
    let pgids = app.agent.process_groups();
    let wanted = scan_wanted(
        app.agent.threads().values(),
        pgids.is_empty(),
        app.now.instant,
    );
    wanted.then_some(Sub::Procs(pgids))
}

/// A message of the background processes in the agent group. True when the quit may go on, or a
/// key answered the question of the quit (BG-4).
pub(in crate::core) fn quit_msg(app: &mut App, cmds: &mut Commands, msg: agent::Msg) -> bool {
    let outs = events::agent_update(app, cmds, msg);
    let goes = outs.iter().rev().find_map(|out| match out {
        AgentOut::Processes(Said::MayQuit(may)) => Some(*may),
        AgentOut::Processes(Said::Answered) => Some(true),
        _ => None,
    });
    events::agent_said(app, cmds, outs);
    goes.unwrap_or(false)
}

/// What the background processes and the log of the agent tell the root: it places the new
/// groups in a thread, shows the lines in the status bar, and keeps the quit or lets it go on
/// (BG-1, BG-4, FAIL-1, COMMAND-8).
pub(in crate::core) fn said(app: &mut App, cmds: &mut Commands, said: Said) {
    match said {
        Said::Place(groups) => place(app, cmds, groups),
        Said::Flash(text) => info::flash(app, text),
        // A failure of the log shows after the line that shows, so a refusal of the same stop
        // stays in sight (BG-3, FAIL-1, COMMAND-8).
        Said::Tell(text) => info::flash_each(app, [text]),
        Said::MayQuit(may) => app.quit &= may,
        Said::Answered => app.quit = true,
    }
}

/// The background processes asked for the thread of each new group of a scan, from the process
/// that it runs under and its start. The root finds the thread, a rule across the background and
/// the agent (COMP-9); a command that a step runs now is not in the background yet.
fn place(app: &mut App, cmds: &mut Commands, groups: Vec<(u32, Instant)>) {
    let thread = |app: &App, (under, started): (u32, Instant)| {
        let key = owner(app, under, started);
        let runs = app
            .agent
            .threads()
            .get(&key)
            .and_then(|t| exec_step(t, started, true));
        runs.is_none().then_some(key)
    };
    let threads = groups.into_iter().map(|g| thread(app, g)).collect();
    events::agent_msg(app, cmds, agent::Msg::processes_placed(threads));
}

/// The thread of a process: the Claude Code session that it runs under, or the agent session
/// whose last command step started before it.
fn owner(app: &App, under: u32, started: Instant) -> String {
    if let Some(n) = (0..SESSIONS).find(|n| app.agent.slot_pid(*n) == Some(under)) {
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
