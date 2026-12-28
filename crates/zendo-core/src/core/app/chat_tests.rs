use super::{input, take_attach, take_message};
use crate::core::agent;
use crate::core::app::SafeCmd;
use crate::core::app::new::tests;
use crate::core::app::{
    App, Cmd, Commands, Outgoing, Task, chat_keys, events, session_key, side_info,
};
use crate::core::shared::Item;
use crate::core::shared::agent::Attachment;
use crate::core::shared::agent::ChatAsk as ChatCmd;
use std::path::PathBuf;

// CLAUDE-59, CLAUDE-60: the root takes what leaves the chat input as the value that its caller
// needs: the files that wait for the question, and the message for Claude Code with its chips. The
// text that a question takes leaves in the agent group
// (`wish_input_tests::send_answers_the_question_with_the_text_of_the_input`).
#[test]
fn the_root_takes_what_leaves_the_chat_input() {
    let mut app = tests::app();
    let mut cmds = Commands::default();
    let file = Attachment::File(PathBuf::from("/r/notes/b.md"));
    let chip = |n| agent::Msg::input_chip(n, "b.md".into(), None, Some(file.clone()), false);
    input(&mut app, &mut cmds, |n| {
        agent::Msg::input_type(n, "why ".into())
    });
    input(&mut app, &mut cmds, chip);
    input(&mut app, &mut cmds, |n| {
        agent::Msg::input_give_attach(n, vec![file.clone()])
    });
    assert_eq!(take_attach(&mut app, &mut cmds), [file]);
    let (text, chips) = take_message(&mut app, &mut cmds, 0).expect("the message leaves");
    assert!(text.starts_with("why "), "{text}");
    assert_eq!(chips.len(), 1, "{chips:?}");
}

// CLAUDE-47: the queue of a thread goes back into the input of its session while another session
// is active. The name of a pasted image labels its chip in its session in the agent group
// (`agent_tests::the_name_of_an_image_reaches_its_chip_in_the_group`).
#[test]
fn background_changes_go_to_the_input_of_their_session() {
    let mut a = tests::app();
    let mut cmds = Commands::default();
    // A turn runs, so the next question waits in the queue.
    let now = a.now;
    drop(tests::agent_in(&mut a).update(
        agent::Msg::thread_send(
            session_key(0),
            Outgoing {
                question: "first".into(),
                text: String::new(),
                attach: Vec::new(),
                reads: Vec::new(),
                sent: None,
                command: false,
                n: 1,
                fresh: false,
            },
            None,
        ),
        now,
    ));
    drop(tests::agent_in(&mut a).update(
        agent::Msg::thread_ask(
            session_key(0),
            Outgoing {
                question: "queued".into(),
                text: String::new(),
                attach: Vec::new(),
                reads: Vec::new(),
                sent: None,
                command: false,
                n: 1,
                fresh: false,
            },
        ),
        now,
    ));
    a.state.session = 1;
    chat_keys::queue_to_input(&mut a, &mut cmds, &session_key(0));
    assert_eq!(
        a.agent.input_text(side_info::input_slot(&a)),
        "",
        "the active session does not change"
    );
    let first = a.agent.input_text(0);
    assert!(first.contains("queued"), "{first}");
}

/// A click on the chip `content` of a message in the chat of agent session 0.
fn click(app: &mut App, cmds: &mut Commands, content: &str) {
    let msg = agent::Msg::chip_click_message(0, content.into());
    events::agent_msg(app, cmds, msg);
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

// CLAUDE-78, CLAUDE-72 (C-11 of #132): `chat.steer_now` while an agent that cannot steer answers
// sends nothing: the text stays in the input, and the thread says why.
#[test]
fn steer_now_for_an_agent_that_cannot_steer_keeps_the_input() {
    use crate::core::app::step;
    use crate::keys::{ChatAct, KeyCode, KeyEvent, KeyModifiers};
    let mut a = tests::app();
    let now = a.now;
    let out = Outgoing {
        question: "first".into(),
        text: "first".into(),
        attach: Vec::new(),
        reads: Vec::new(),
        sent: None,
        command: false,
        n: 1,
        fresh: false,
    };
    drop(tests::agent_in(&mut a).update(agent::Msg::thread_send(session_key(0), out, None), now));
    step::run(&mut a, |app, cmds| {
        input(app, cmds, |n| agent::Msg::input_type(n, "b".into()));
        let k = KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL);
        chat_keys::key_panel(app, cmds, k, Some(ChatAct::SteerNow));
    });
    assert_eq!(a.agent.input_text(side_info::input_slot(&a)), "b");
    let t = &a.agent.threads()[session_key(0).as_str()];
    assert!(t.waiting_messages().is_empty());
    let info = t.items().last().cloned();
    assert!(
        matches!(&info, Some(Item::Info(s)) if s.contains("takes no message")),
        "{info:?}"
    );
}

// INTER-14, HISTORY-5 (C-6 of #132): `up` in the chat input takes a waiting message back into the
// input, and `down` back to the draft gives it back to the waiting messages.
#[test]
fn up_takes_a_waiting_message_back_and_down_gives_it_back() {
    use crate::core::app::step;
    use crate::keys::{ChatAct, KeyCode, KeyEvent, KeyModifiers};
    let mut a = tests::app();
    let now = a.now;
    let out = |q: &str| Outgoing {
        question: q.into(),
        text: q.into(),
        attach: Vec::new(),
        reads: Vec::new(),
        sent: None,
        command: false,
        n: 0,
        fresh: false,
    };
    drop(tests::agent_in(&mut a).update(
        agent::Msg::thread_send(session_key(0), out("first"), None),
        now,
    ));
    let key = |app: &mut App, act: ChatAct, code: KeyCode| {
        step::run(app, |app, cmds| {
            chat_keys::key_panel(
                app,
                cmds,
                KeyEvent::new(code, KeyModifiers::NONE),
                Some(act),
            )
        });
    };
    step::run(&mut a, |app, cmds| {
        input(app, cmds, |n| agent::Msg::input_type(n, "x".into()));
    });
    key(&mut a, ChatAct::Send, KeyCode::Enter);
    let waiting = |a: &App| {
        a.agent.threads()[session_key(0).as_str()]
            .waiting_messages()
            .len()
    };
    assert_eq!(waiting(&a), 1, "x waits");
    key(&mut a, ChatAct::Up, KeyCode::Up);
    assert_eq!(a.agent.input_text(side_info::input_slot(&a)), "x");
    assert_eq!(waiting(&a), 0, "up took it back");
    key(&mut a, ChatAct::Down, KeyCode::Down);
    assert_eq!(waiting(&a), 1, "down gave it back");
}
