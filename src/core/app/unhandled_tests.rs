//! The fallback of the core for a message without a handler.
use super::{Cmd, Commands, Msg, unhandled, unhandled_kind};

// The temporary behavior of docs/milestones/structural-refactor.md: if a message has no handler,
// then the core shows a warning in the status bar and returns one command that writes a line to
// the log, and does not panic, in a debug build either, so that unsaved edits stay. The core does
// no IO for it (CORE-1): the line goes to the log as a command.
#[test]
fn a_message_without_a_handler_warns_and_logs_one_line_without_a_panic() {
    let mut app = crate::core::app::new::tests::app();
    let mut cmds = Commands::default();
    unhandled(&mut app, &mut cmds, &Msg::Tick);
    let flash = app.status.view().said.unwrap_or_default();
    assert_eq!(flash, "zendo: a message without a handler: Tick", "the warning of the status bar");
    let cmds = cmds.into_vec();
    assert!(matches!(&cmds[..], [Cmd::Log(lines)] if lines == &["zendo: a message without a handler: Tick"]), "one line for the log: {cmds:?}");
}

// The temporary behavior of docs/milestones/structural-refactor.md: a caller that knows only the
// kind of the message, as the news of the language servers, whose copy would cost a clone of each
// answer, gets the same warning and the same line for the log.
#[test]
fn a_kind_without_a_handler_warns_and_logs_one_line() {
    let mut app = crate::core::app::new::tests::app();
    let mut cmds = Commands::default();
    unhandled_kind(&mut app, &mut cmds, "Lsp");
    let flash = app.status.view().said.unwrap_or_default();
    assert_eq!(flash, "zendo: a message without a handler: Lsp", "the warning of the status bar");
    let cmds = cmds.into_vec();
    assert!(matches!(&cmds[..], [Cmd::Log(lines)] if lines == &["zendo: a message without a handler: Lsp"]), "one line for the log: {cmds:?}");
}
