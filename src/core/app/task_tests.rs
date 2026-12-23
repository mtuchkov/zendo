//! The tasks of the requests with a ticket.
use super::{Cmd, Task, Ticket, Why};
use crate::core::agent::chat_input::Cmd as ChatCmd;
use crate::core::app::SafeCmd;
use crate::core::app::new::tests;
use crate::core::app::{
    App, chip_keys, files_apply, find as app_find, library as app_library, work as app_work,
};
use crate::core::docs::{find as core_find, library as core_library, tabs, work as core_work};
use crate::core::media::{self, attention};
use crate::core::shared::disk::Source;
use crate::core::{agent, app, docs};

// TICKET-6, TICKET-8: a cancel names the field and the ticket: the tickets of two fields can be
// equal.
#[test]
fn a_cancel_names_the_field_and_the_ticket() {
    let ticket = app::Latest::<()>::default().start().0;
    let preview = Cmd::docs(core_find::Cmd::Preview {
        ticket,
        path: "a.md".into(),
        line: 0,
        width: 80,
        height: 20,
    });
    assert_eq!(preview.task(), Some((Task::Preview, ticket)));
    assert!(
        matches!(Cmd::cancel(Task::Preview, Some(ticket)), Some(Cmd::Safe(SafeCmd::Cancel(Task::Preview, t))) if t == ticket)
    );
    // The read of the file of a step click (A5R-2).
    let step = Cmd::Read {
        why: Why::Step {
            place: "a.md".into(),
            line: None,
            output: None,
            ticket,
        },
        source: Source::File("a.md".into()),
    };
    assert_eq!(step.task(), Some((Task::Step, ticket)));
    // The question of the tabs of session 2, which goes through the docs group (TABS-21).
    let tabs = Cmd::docs(docs::Cmd::Tabs {
        session: 2,
        ask: tabs::Cmd::Whose {
            ticket,
            files: Default::default(),
        },
    });
    assert_eq!(tabs.task(), Some((Task::TabsWhose(2), ticket)));
    assert!(Cmd::cancel(Task::Peek, None).is_none());
    assert_eq!(
        Cmd::Safe(SafeCmd::Sound(media::SafeCmd::Attention(
            attention::SafeCmd::Ring
        )))
        .task(),
        None
    );
}

/// The cancels among `cmds`, with their field and ticket.
fn cancels(cmds: app::Commands) -> Vec<(Task, Ticket)> {
    cmds.into_vec()
        .into_iter()
        .filter_map(|c| {
            if let Cmd::Safe(SafeCmd::Cancel(task, ticket)) = c {
                Some((task, ticket))
            } else {
                None
            }
        })
        .collect()
}

// TICKET-6, TICKET-7 (B4A-10): the root gives the cancel of each component with the field of the
// component and the ticket of the old request: the preview of find, the chip window, the head of
// the delta and the held key of the other version.
#[test]
fn the_root_gives_each_cancel_with_its_field() {
    use crate::core::app::Commands;
    let mut app = tests::app();
    let ticket = app::Latest::<()>::default().start().0;
    // The preview of find.
    let mut cmds = Commands::default();
    app_find::find_said(&mut app, &mut cmds, core_find::Out::Cancel(ticket));
    assert_eq!(cancels(cmds), [(Task::Preview, ticket)]);
    chip_window_cancels(&mut app);
    head_cancels(&mut app);
    peek_cancels(&mut app);
}

/// The chip window of session 0: a double-click on a chip of a file, then the close.
fn chip_window_cancels(app: &mut App) {
    use crate::core::app::Commands;
    let mut cmds = Commands::default();
    let content = "@/repo/a.md".to_string();
    use crate::core::agent::chat_input::composer::window::Msg as Window;
    chip_keys::chip_msg(
        app,
        &mut cmds,
        0,
        Window::ClickMessage {
            content: content.clone(),
        },
    );
    chip_keys::chip_msg(app, &mut cmds, 0, Window::ClickMessage { content });
    let opened = cmds
        .into_vec()
        .into_iter()
        .find_map(|c| {
            if let Cmd::Agent(agent::Cmd::ChatInput(ChatCmd::OpenChip { ticket, .. })) = c {
                Some(ticket)
            } else {
                None
            }
        })
        .expect("the chip file is asked");
    let mut cmds = Commands::default();
    chip_keys::chip_msg(app, &mut cmds, 0, Window::Close);
    assert_eq!(cancels(cmds), [(Task::Chip(0), opened)]);
}

/// The head of the delta: the pane opens, asks, and closes.
fn head_cancels(app: &mut App) {
    use crate::core::app::Commands;
    use crate::core::docs::work::Msg as WorkMsg;
    let mut cmds = Commands::default();
    let work = |app: &mut App, cmds: &mut Commands, msg| {
        files_apply::docs_msg(app, cmds, docs::Msg::Work(msg))
    };
    work(app, &mut cmds, WorkMsg::Toggle);
    app_work::ask_head_of(app, &mut cmds, "a.md".into());
    let asked = cmds
        .into_vec()
        .into_iter()
        .find_map(|c| {
            if let Cmd::Docs(docs::Cmd::Work(core_work::Cmd::Read { ticket, .. })) = c {
                Some(ticket)
            } else {
                None
            }
        })
        .expect("the head is asked");
    let mut cmds = Commands::default();
    work(app, &mut cmds, WorkMsg::Toggle);
    assert_eq!(cancels(cmds), [(Task::Head, asked)]);
}

/// The held key of the other version: the hold starts a read, and the end of the hold cancels it.
fn peek_cancels(app: &mut App) {
    use crate::core::app::Commands;
    use crate::core::shared::Other;
    let mut cmds = Commands::default();
    let held = app_library::ask(
        app,
        &mut cmds,
        core_library::Msg::PeekHold {
            other: Other::Main,
            doc: true,
        },
    );
    let read = held
        .into_iter()
        .find_map(|e| {
            if let core_library::Out::Peek(ticket) = e {
                Some(ticket)
            } else {
                None
            }
        })
        .expect("a read");
    let mut cmds = Commands::default();
    app_library::ask(
        app,
        &mut cmds,
        core_library::Msg::PeekKey {
            up: true,
            held: true,
        },
    );
    assert_eq!(cancels(cmds), [(Task::Peek, read)]);
}
