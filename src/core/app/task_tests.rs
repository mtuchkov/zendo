//! The tasks of the requests with a ticket.
use super::{Cmd, Task, Ticket, Why};

// TICKET-6, TICKET-8: a cancel names the field and the ticket: the tickets of two fields can be
// equal.
#[test]
fn a_cancel_names_the_field_and_the_ticket() {
    let ticket = crate::core::app::Latest::<()>::default().start().0;
    let preview = Cmd::Docs(crate::core::docs::Cmd::Find(crate::core::find::Cmd::Preview { ticket, path: "a.md".into(), line: 0, width: 80, height: 20 }));
    assert_eq!(preview.task(), Some((Task::Preview, ticket)));
    assert!(matches!(Cmd::cancel(Task::Preview, Some(ticket)), Some(Cmd::Cancel(Task::Preview, t)) if t == ticket));
    // The read of the file of a step click (A5R-2).
    let step = Cmd::Read { why: Why::Step { place: "a.md".into(), line: None, output: None, ticket }, source: crate::docs::disk::Source::File("a.md".into()) };
    assert_eq!(step.task(), Some((Task::Step, ticket)));
    // The question of the tabs of session 2, which goes through the docs group (TABS-21).
    let tabs = Cmd::Docs(crate::core::docs::Cmd::Tabs { session: 2, ask: crate::core::tabs::Cmd::Whose { ticket, files: Default::default() } });
    assert_eq!(tabs.task(), Some((Task::TabsWhose(2), ticket)));
    assert!(Cmd::cancel(Task::Peek, None).is_none());
    assert_eq!(Cmd::Attention(crate::core::attention::Cmd::Ring).task(), None);
}

/// The cancels among `cmds`, with their field and ticket.
fn cancels(cmds: crate::core::app::Commands) -> Vec<(Task, Ticket)> {
    cmds.into_vec().into_iter().filter_map(|c| if let Cmd::Cancel(task, ticket) = c { Some((task, ticket)) } else { None }).collect()
}

// TICKET-6, TICKET-7 (B4A-10): the root gives the cancel of each component with the field of the
// component and the ticket of the old request: the preview of find, the chip window, the head of
// the delta and the held key of the other version.
#[test]
fn the_root_gives_each_cancel_with_its_field() {
    use crate::core::app::Commands;
    use crate::core::work::Msg as WorkMsg;
    let mut app = crate::core::app::new::tests::app();
    let ticket = crate::core::app::Latest::<()>::default().start().0;
    // The preview of find.
    let mut cmds = Commands::default();
    crate::core::app::find::find_said(&mut app, &mut cmds, crate::core::find::Out::Cancel(ticket));
    assert_eq!(cancels(cmds), [(Task::Preview, ticket)]);
    // The chip window of session 0: a double-click on a chip of a file, then the close.
    let mut cmds = Commands::default();
    let (content, at) = ("@/repo/a.md".to_string(), std::time::Instant::now());
    use crate::core::chat_input::window::Msg as Window;
    crate::core::app::chip_keys::chip_msg(&mut app, &mut cmds, 0, Window::ClickMessage { content: content.clone(), at });
    crate::core::app::chip_keys::chip_msg(&mut app, &mut cmds, 0, Window::ClickMessage { content, at });
    let opened = cmds.into_vec().into_iter().find_map(|c| if let Cmd::OpenChip { ticket, .. } = c { Some(ticket) } else { None }).expect("the chip file is asked");
    let mut cmds = Commands::default();
    crate::core::app::chip_keys::chip_msg(&mut app, &mut cmds, 0, Window::Close);
    assert_eq!(cancels(cmds), [(Task::Chip(0), opened)]);
    // The head of the delta: the pane opens, asks, and closes.
    let mut cmds = Commands::default();
    let work = |app: &mut crate::core::app::App, cmds: &mut Commands, msg| crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Work(msg));
    work(&mut app, &mut cmds, WorkMsg::Toggle);
    crate::core::app::work::ask_head_of(&mut app, &mut cmds, "a.md".into());
    let asked = cmds.into_vec().into_iter().find_map(|c| if let Cmd::Docs(crate::core::docs::Cmd::Work(crate::core::work::Cmd::Read { ticket, .. })) = c { Some(ticket) } else { None }).expect("the head is asked");
    let mut cmds = Commands::default();
    work(&mut app, &mut cmds, WorkMsg::Toggle);
    assert_eq!(cancels(cmds), [(Task::Head, asked)]);
    // The held key of the other version: the hold starts a read, and the end of the hold cancels it.
    use crate::core::shared::Other;
    let mut cmds = Commands::default();
    let held = crate::core::app::library::ask(&mut app, &mut cmds, crate::core::library::Msg::PeekHold { other: Other::Main, doc: true });
    let read = held.into_iter().find_map(|e| if let crate::core::library::Out::Peek(ticket) = e { Some(ticket) } else { None }).expect("a read");
    let mut cmds = Commands::default();
    crate::core::app::library::ask(&mut app, &mut cmds, crate::core::library::Msg::PeekKey { up: true, held: true });
    assert_eq!(cancels(cmds), [(Task::Peek, read)]);
}
