//! The constructors of the messages of the docs group and of the agent group (COMP-5).
use crate::core::agent::chat_input::{Msg as ChatMsg, News};
use crate::core::agent::{side_chats, terms_io};
use crate::core::app::{App, At, Cmd, Msg, step};
use crate::core::docs::{editor, work};
use crate::core::{agent, docs};
use std::fmt::Debug;

// COMP-5: the root wraps the news of a child of the docs group, or the news of the group, into
// its message for the group.
#[test]
fn the_news_of_the_docs_group_is_a_message_of_the_root() {
    assert!(matches!(
        Msg::docs(work::News::DiffFailed(3)),
        Msg::Docs(docs::News::Work(work::News::DiffFailed(3)))
    ));
    let news = docs::News::Editor(editor::News::Spare("room".to_string()));
    assert!(matches!(
        Msg::docs(news),
        Msg::Docs(docs::News::Editor(editor::News::Spare(_)))
    ));
}

// COMP-5: the root wraps the answer of a child of the agent group, or the message of the group,
// into its message for the group.
#[test]
fn the_answers_of_the_agent_group_are_a_message_of_the_root() {
    let dropped = News::Dropped {
        text: "a.md".to_string(),
        files: None,
    };
    assert!(matches!(
        Msg::agent(dropped),
        Msg::Agent(agent::Msg::Chat(ChatMsg::News(News::Dropped {
            files: None,
            ..
        })))
    ));
    assert!(matches!(
        Msg::agent(side_chats::Told::Failed { ticket: 1 }),
        Msg::Agent(agent::Msg::Sides(side_chats::Msg::Told(_)))
    ));
    assert!(matches!(
        Msg::agent(terms_io::News::Screens(Vec::new())),
        Msg::Agent(agent::Msg::Terms(terms_io::Msg::News(
            terms_io::News::Screens(_)
        )))
    ));
}

// MSG-6, COMMAND-4: a message and a command hold data only: their enums name no function, no
// handle and no channel, and each is a value that goes to another thread and prints. COMMAND-3:
// the commands are one enum, the one that `update` returns.
#[test]
fn a_message_and_a_command_hold_data_only() {
    let marks = [
        "fn(",
        "Fn(",
        "FnOnce(",
        "FnMut(",
        "dyn ",
        "Sender",
        "Receiver",
        "JoinHandle",
        "Arc<",
        "Rc<",
        "Mutex",
        "RefCell",
        "Notify",
        "Child",
        "File>",
    ];
    let holds = |text: &str| {
        text.lines()
            .filter(|line| !line.trim_start().starts_with("//"))
            .filter(|line| marks.iter().any(|mark| line.contains(mark)))
            .count()
    };
    let found: Vec<(&str, usize)> = [
        ("msg.rs", holds(include_str!("msg.rs"))),
        ("cmd.rs", holds(include_str!("cmd.rs"))),
    ]
    .into_iter()
    .filter(|(_, n)| *n > 0)
    .collect();
    assert!(
        found.is_empty(),
        "a message or a command holds more than data: {found:?}"
    );
    fn data<T: Send + Debug + 'static>() {}
    data::<Msg>();
    data::<Cmd>();
    let _: fn(&mut App, Msg, At) -> Vec<Cmd> = step::update;
}
