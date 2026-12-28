//! The leaving group (WRITE-7), and what the root does with its outs (COMP-3): it quits as the
//! quit key does, ends the actions that wait, and runs the steps of the quit.
use super::{App, Cmd, Commands};
use crate::core::app::leaving_group::{self, Out};
use crate::core::app::{cli, count, input, quit_wait};

/// A message of the leaving group.
///
/// A way out quits as the quit key does, unless a quit is asked already, and the quit of a test
/// quits as the key does; the steps of the quit run, and the ending keeps what they decided, which
/// the loop reads through `query::quits` (WRITE-7, CORE-3); the end of a run ends the actions that
/// wait (RESP-9).
pub(in crate::core) fn leaving_msg(app: &mut App, cmds: &mut Commands, msg: leaving_group::Msg) {
    for out in app.leaving.update(msg) {
        match out {
            Out::Quit { again } if again || !app.quit => input::quit(app, cmds),
            Out::Quit { .. } => {}
            Out::EndActions => count::end_actions(app, cmds),
            // The rule of the quit stays in the root (COMP-9): after the settle of the ending it
            // asks the terminals of the agent before the quit of the background processes, both
            // children of the agent group, and then tells the docs and the status line; the group
            // hears the answer as its own message.
            Out::Settle => {
                let ends = cli::settle_quit(app, cmds);
                leaving_msg(app, cmds, leaving_group::Msg::settled(ends));
            }
            // The window of the quit: its failed writes go again (WRITE-45), or the quit ends
            // (WRITE-49).
            Out::Again(again) => quit_wait::again(app, cmds, again),
            Out::Back => app.quit = false,
            Out::Quits(quit) => cmds.push(Cmd::Quit(quit)),
        }
    }
}

#[cfg(test)]
#[path = "leaving_tests.rs"]
mod tests;
