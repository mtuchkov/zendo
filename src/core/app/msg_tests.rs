//! The constructors of the messages of the docs group and of the agent group (COMP-5).
use crate::core::app::Msg;
use crate::core::chat_input::{Msg as ChatMsg, News};
use crate::core::{agent, board_link, docs, editor, link, side_chats, terms_io, work};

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
        Msg::AgentGroup(agent::Msg::Chat(ChatMsg::News(News::Dropped {
            files: None,
            ..
        })))
    ));
    assert!(matches!(
        Msg::agent(side_chats::Told::Failed { ticket: 1 }),
        Msg::AgentGroup(agent::Msg::Sides(side_chats::Msg::Told(_)))
    ));
    assert!(matches!(
        Msg::agent(agent::Msg::Board(board_link::Msg::Quit)),
        Msg::AgentGroup(agent::Msg::Board(board_link::Msg::Quit))
    ));
    assert!(matches!(
        Msg::agent(terms_io::News::Screens(Vec::new())),
        Msg::AgentGroup(agent::Msg::TermIo(terms_io::Msg::News(
            terms_io::News::Screens(_)
        )))
    ));
    assert!(matches!(
        Msg::agent(link::News::ApiChecked(None)),
        Msg::AgentGroup(agent::Msg::Link(link::Msg::News(link::News::ApiChecked(
            None
        ))))
    ));
}
