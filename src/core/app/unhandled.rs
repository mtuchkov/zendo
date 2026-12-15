//! The fallback of the core for a message that no group of `step` takes: the temporary behavior
//! of docs/milestones/structural-refactor.md, until `step` is one exhaustive `match`.
use super::{App, Cmd, Commands, Msg};
use crate::core::app::info;

/// A message without a handler: a warning in the status bar and a line for the log, no panic.
pub(crate) fn unhandled(app: &mut App, cmds: &mut Commands, msg: &Msg) {
    unhandled_kind(app, cmds, msg.kind());
}

/// `unhandled` for a message of the kind `kind`, where a copy of the message would cost more than
/// its kind, as the news of the language servers with their answers.
pub(crate) fn unhandled_kind(app: &mut App, cmds: &mut Commands, kind: &'static str) {
    let line = format!("zendo: a message without a handler: {kind}");
    info::flash(app, line.clone());
    cmds.push(Cmd::Log(vec![line]));
}

#[cfg(test)]
#[path = "unhandled_tests.rs"]
mod tests;
