//! The fallback of the core for a message without a handler.
use super::*;

// The temporary behavior of docs/milestones/structural-refactor.md: if a message has no handler,
// then the core shows a warning in the status bar and returns one command that writes a line to
// the log, and does not panic, in a debug build either, so that unsaved edits stay. The core does
// no IO for it (CORE-1): the line goes to the log as a command.
#[test]
fn a_message_without_a_handler_warns_and_logs_one_line_without_a_panic() {
    let mut app = crate::core::app::new::tests::app();
    let mut cmds = Commands::default();
    unhandled(&mut app, &mut cmds, &Msg::Pulse);
    let flash = app.status.flash().as_ref().map(|(text, _)| text.clone()).unwrap_or_default();
    assert_eq!(flash, "zendo: a message without a handler: Pulse", "the warning of the status bar");
    let cmds = cmds.into_vec();
    assert!(matches!(&cmds[..], [Cmd::Log(lines)] if lines == &["zendo: a message without a handler: Pulse"]), "one line for the log: {cmds:?}");
}
