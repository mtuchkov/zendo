//! The fallback of the core for a message that no group of `step` takes: the temporary behavior
//! of docs/milestones/structural-refactor.md, until `step` is one exhaustive `match`.
use super::*;

/// A message without a handler: a warning in the status bar and a line for the log, no panic.
pub(crate) fn unhandled(app: &mut App, cmds: &mut Commands, msg: &Msg) {
    let line = format!("zendo: a message without a handler: {}", msg.kind());
    crate::core::app::info::flash(app, line.clone());
    cmds.push(Cmd::Log(vec![line]));
}

#[cfg(test)]
#[path = "unhandled_tests.rs"]
mod tests;
