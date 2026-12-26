//! The constructors of the messages of the docs group and of the agent group (COMP-5).
use crate::core::agent::FilesDropped;
use crate::core::app::{App, At, Cmd, Msg, step};
use crate::core::docs;
use crate::core::screen::status;
use crate::core::shared::agent::ForkTold as Told;
use crate::core::shared::editor_io;
use crate::core::shared::session::TermNews;
use crate::core::shared::work_io;
use std::fmt::Debug;

// COMP-5: the root wraps the news of a child of the docs group, or the news of the group, into
// its message for the group.
#[test]
fn the_news_of_the_docs_group_is_a_message_of_the_root() {
    assert!(matches!(
        Msg::docs(work_io::News::DiffFailed(3)),
        Msg::Docs(docs::News::Work(work_io::News::DiffFailed(3)))
    ));
    let news = docs::News::Editor(editor_io::News::Spare("room".to_string()));
    assert!(matches!(
        Msg::docs(news),
        Msg::Docs(docs::News::Editor(editor_io::News::Spare(_)))
    ));
}

// COMP-5: the root wraps the answer of a child of the agent group, or the message of the group,
// into its message for the group.
#[test]
fn the_answers_of_the_agent_group_are_a_message_of_the_root() {
    let dropped = FilesDropped::dropped("a.md".to_string(), None);
    assert_eq!(
        format!("{:?}", Msg::agent(dropped)),
        r#"Agent(FilesDropped(FilesDropped(Dropped { text: "a.md", files: None })))"#
    );
    assert_eq!(
        format!("{:?}", Msg::agent(Told::Failed { ticket: 1 })),
        "Agent(Sessions(Sides(Told(Failed { ticket: 1 }))))"
    );
    assert_eq!(
        format!("{:?}", Msg::agent(TermNews::Screens(Vec::new()))),
        "Agent(Sessions(Terms(News(Screens([])))))"
    );
}

// FAIL-6, S76-5: the words that the runtime says, such as what the exit gave up, are a message
// of the root for the status bar; the runtime names no child of the root for them.
#[test]
fn the_words_of_the_runtime_are_a_message_of_the_status_bar() {
    assert!(matches!(
        Msg::say("gave up the write of a.md".to_string()),
        Msg::Status(status::Msg::Say(words)) if words == "gave up the write of a.md"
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
