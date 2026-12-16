use super::{input, take_attach, take_message, take_text};
use crate::agent::Attachment;
use crate::core::app::SafeCmd;
use crate::core::app::new::tests;
use crate::core::app::{
    App, Cmd, Commands, ComposerMsg, Outgoing, Task, chat_keys, chip_keys, events, info,
    session_key,
};
use crate::core::chat_input::Cmd as ChatCmd;
use crate::core::chat_input::window;
use crate::core::{agent, agent as core_agent, images, transcript};
use crate::testing;
use std::path::PathBuf;

// CLAUDE-59, CLAUDE-60: the root takes what leaves the chat input as the value that its caller
// needs: the files that wait for the question, the message for Claude Code with its chips, and the text.
#[test]
fn the_root_takes_what_leaves_the_chat_input() {
    let mut app = tests::app();
    let mut cmds = Commands::default();
    let file = Attachment::File(PathBuf::from("/r/notes/b.md"));
    let chip = ComposerMsg::AddChip {
        base: "b.md".into(),
        context: None,
        attach: Some(file.clone()),
        at_end: false,
    };
    input(&mut app, &mut cmds, ComposerMsg::TypeStr("why ".into()));
    input(&mut app, &mut cmds, chip);
    input(
        &mut app,
        &mut cmds,
        ComposerMsg::GiveAttach(vec![file.clone()]),
    );
    assert_eq!(take_attach(&mut app, &mut cmds), [file]);
    let (text, chips) = take_message(&mut app, &mut cmds, 0).expect("the message leaves");
    assert!(text.starts_with("why "), "{text}");
    assert_eq!(chips.len(), 1, "{chips:?}");
    input(&mut app, &mut cmds, ComposerMsg::TypeStr("again".into()));
    assert_eq!(take_text(&mut app, &mut cmds), "again");
}

// CLAUDE-47: the queue of a thread goes back into the input of its session, and the name of a
// pasted image labels its chip in the session where the user pasted it, while another session is
// active.
#[test]
fn background_changes_go_to_the_input_of_their_session() {
    let mut a = tests::app();
    let mut cmds = Commands::default();
    let img = PathBuf::from("/tmp/zendo-test-paste.png");
    a.agent.update(
        core_agent::Msg::Input {
            session: 0,
            msg: ComposerMsg::AddChip {
                base: "Image #1".into(),
                context: None,
                attach: Some(Attachment::Image(img.clone())),
                at_end: false,
            },
        },
        testing::at(a.now.instant),
    );
    // A turn runs, so the next question waits in the queue.
    transcript::update(
        a.agent.threads_mut(),
        transcript::Msg::Send {
            key: session_key(0),
            out: Outgoing {
                question: "first".into(),
                text: String::new(),
                attach: Vec::new(),
                reads: Vec::new(),
                sent: None,
                command: false,
                n: 1,
                fresh: false,
            },
            known: None,
            now: a.now.instant,
        },
    );
    transcript::update(
        a.agent.threads_mut(),
        transcript::Msg::Ask {
            key: session_key(0),
            out: Outgoing {
                question: "queued".into(),
                text: String::new(),
                attach: Vec::new(),
                reads: Vec::new(),
                sent: None,
                command: false,
                n: 1,
                fresh: false,
            },
        },
    );
    a.state.session = 1;
    chat_keys::queue_to_input(&mut a, &mut cmds, &session_key(0));
    events::agent_msg(
        &mut a,
        &mut cmds,
        core_agent::Msg::Images(images::Msg::Answer {
            path: img.clone(),
            answer: "red car".into(),
        }),
    );
    assert_eq!(
        info::composer(&a).input().text(),
        "",
        "the active session does not change"
    );
    let first = a.agent.chat().composer(0).input().text();
    assert!(
        first.contains("queued") && first.contains("⟦Image: red car⟧"),
        "{first}"
    );
}

/// A click on the chip `content` of a message in the chat of agent session 0.
fn click(app: &mut App, cmds: &mut Commands, content: &str) {
    let at = app.now.instant;
    let msg = window::Msg::ClickMessage {
        content: content.into(),
        at,
    };
    chip_keys::chip_msg(app, cmds, 0, msg);
}

// TICKET-6, CLAUDE-49: the agent group lifts the open of the file of a chip as its command, and
// the root cancels the older open first, in the order of the step.
#[test]
fn the_cancel_of_an_older_open_of_a_chip_goes_first() {
    let mut app = tests::app();
    let mut cmds = Commands::default();
    click(&mut app, &mut cmds, "@/repo/a.md");
    click(&mut app, &mut cmds, "@/repo/a.md");
    let first = cmds.into_vec();
    let [Cmd::Agent(agent::Cmd::ChatInput(ChatCmd::OpenChip { ticket, .. }))] = &first[..] else {
        panic!("the chip asks for its file: {first:?}")
    };
    let ticket = *ticket;
    let mut cmds = Commands::default();
    click(&mut app, &mut cmds, "@/repo/b.md");
    click(&mut app, &mut cmds, "@/repo/b.md");
    let second = cmds.into_vec();
    assert!(
        matches!(&second[..], [Cmd::Safe(SafeCmd::Cancel(Task::Chip(0), old)), Cmd::Agent(agent::Cmd::ChatInput(ChatCmd::OpenChip { session: 0, .. }))] if *old == ticket),
        "{second:?}"
    );
}
