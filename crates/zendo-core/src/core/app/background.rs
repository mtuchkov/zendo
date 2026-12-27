//! The background processes of the agent and of the Claude Code sessions (docs/zendo/background.md,
//! ADR 0016): zendo finds them in its own process tree, shows them, stops one, and asks at quit.
use super::{App, Commands, Instant, Sub};
use crate::core::agent;
use crate::core::agent::Out as AgentOut;
use crate::core::app::{events, info, side_info};
use crate::core::shared::agent::ProcessesOut as Said;

/// The runtime scans the process tree once a second, only while a command can have gone to
/// the background (ADR 0023): the subscription exists then, with the groups of the list.
pub(in crate::core) fn background_sub(app: &App) -> Option<Sub> {
    let wanted = app.agent.scans_processes(app.now.instant);
    wanted.then(|| Sub::Procs(app.agent.process_groups()))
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

/// The background processes asked for the thread of each new group of a scan: the agent group
/// finds it, with the thread of the chat for a process that no thread runs (COMP-9).
fn place(app: &mut App, cmds: &mut Commands, groups: Vec<(u32, Instant)>) {
    let fallback = side_info::thread_key(app);
    let place = agent::Wish::Place { groups, fallback };
    events::agent_msg(app, cmds, agent::Msg::Wish(place));
}

#[cfg(test)]
#[path = "background_app_tests.rs"]
mod tests;
