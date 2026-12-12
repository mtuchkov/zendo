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

// WORK-15 (issue #186): the runtime answers the read of the head of the delta with `BaseRead`. A
// plain `WasRead` of it is no message without a handler: its text goes to the delta as the head,
// as the text of a `BaseRead` with no word about its base does.
#[test]
fn a_plain_read_of_the_head_of_the_delta_goes_to_the_delta() {
    use crate::core::app::WorkMsg;
    let mut app = crate::core::app::new::tests::app();
    let mut cmds = Commands::default();
    let work = |app: &mut App, cmds: &mut Commands, msg| crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Work(msg));
    work(&mut app, &mut cmds, WorkMsg::Toggle);
    work(&mut app, &mut cmds, WorkMsg::AskHead("a.md".into()));
    let ticket = cmds.into_vec().into_iter().find_map(|c| if let Cmd::Read { why: Why::DeltaHead(_, ticket), .. } = c { Some(ticket) } else { None }).expect("the head is asked");
    let at = app.now;
    let cmds = crate::core::app::step::update(&mut app, Msg::WasRead { why: Why::DeltaHead("a.md".into(), ticket), text: Some("old".into()) }, at);
    assert!(!cmds.iter().any(|c| matches!(c, Cmd::Log(_))), "no line of the fallback: {cmds:?}");
    assert_eq!(app.docs.work().head_of("a.md"), Some(&Some("old".to_string())), "the text is the head");
}
