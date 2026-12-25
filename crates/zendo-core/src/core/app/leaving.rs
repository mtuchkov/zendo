//! The leaving group (docs/zendo/background.md, WRITE-7), and what the root does with its outs
//! (COMP-3, COMP-6): it quits as the quit key does, ends the actions that wait, runs the steps of
//! the quit, places the new background processes in a thread, shows the lines in the chats and in
//! the status bar, and passes the commands to the runtime. The group decides the messages between
//! its children: the failure of the log of a stop goes to the log of the agent (COMP-8).
use super::{App, Cmd, Commands};
use crate::core::app::leaving_group::{self, Out};
use crate::core::app::{background, cli, count, info, input};

/// A message of the leaving group, at the time of the step. True when the quit may go on, or a
/// key answered the question of the quit (BG-4).
///
/// A way out quits as the quit key does, unless a quit is asked already, and the quit of a test
/// quits as the key does; the steps of the quit run, and the ending keeps what they decided, which
/// the loop reads through `query::quits` (WRITE-7, CORE-3); the end of a run ends the actions that
/// wait (RESP-9).
pub(in crate::core) fn leaving_msg(
    app: &mut App,
    cmds: &mut Commands,
    msg: leaving_group::Msg,
) -> bool {
    let mut goes = false;
    let terminals = background::terminals(app);
    for out in app.leaving.update(msg, app.now.instant, &terminals) {
        match out {
            Out::Quit { again } if again || !app.quit => input::quit(app, cmds),
            Out::Quit { .. } => {}
            Out::EndActions => count::end_actions(app, cmds),
            // The rule of the quit stays in the root (COMP-9): after the settle of the ending it
            // asks the terminals of the agent, which are outside the group, before the quit of
            // the processes, and then tells the docs and the status line; the group asks and
            // hears the answer as its own message, as `Place` and `Placed` do.
            Out::Settle => {
                let ends = cli::settle_quit(app, cmds);
                leaving_msg(app, cmds, leaving_group::Msg::settled(ends));
            }
            // The runtime writes the signal of a stop into `.zendo/agent.log` (BG-3, BG-9), and
            // the lines of the start (TRUST-10).
            Out::Ask(ask) => cmds.push(Cmd::Leaving(ask)),
            Out::Place(groups) => background::place(app, cmds, groups),
            Out::Info { key, text } => background::info(app, cmds, key, text),
            Out::Flash(text) => info::flash(app, text),
            // A failure of the log shows after the line that shows, so a refusal of the same stop
            // stays in sight (BG-3, FAIL-1, COMMAND-8).
            Out::Tell(text) => info::flash_each(app, [text]),
            Out::MayQuit(may) => {
                app.quit &= may;
                goes = may;
            }
            Out::Answered => (app.quit, goes) = (true, true),
        }
    }
    goes
}

#[cfg(test)]
#[path = "leaving_tests.rs"]
mod tests;
