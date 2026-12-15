//! The messages and the commands of the children of the agent group, wrapped by the group
//! (COMP-5).
use std::path::PathBuf;

use crate::core::agent::{Cmd, Msg};
use crate::core::board_link::BoardAsk;
use crate::core::chat_input::{Msg as ChatMsg, News};
use crate::core::terms_io::TermCmd;
use crate::core::{board_link, chat_input, link, side_chats, terms_io};

// COMP-5, COMP-6: the message of the board, the answer of the side chats, the news of the chat
// inputs, the news of the terminals and the news of the link become the message of the group for
// that child.
#[test]
fn the_answers_of_each_child_become_the_message_of_the_group() {
    assert!(matches!(
        Msg::from(board_link::Msg::Stirred(vec!["a".to_string()])),
        Msg::Board(board_link::Msg::Stirred(alive)) if alive == ["a"]
    ));
    assert!(matches!(
        Msg::from(side_chats::Told::Failed { ticket: 2 }),
        Msg::Sides(side_chats::Msg::Told(side_chats::Told::Failed {
            ticket: 2
        }))
    ));
    let listed = News::FilesListed {
        session: 1,
        files: vec![PathBuf::from("a.md")],
    };
    assert!(matches!(
        Msg::from(listed),
        Msg::Chat(ChatMsg::News(News::FilesListed { session: 1, .. }))
    ));
    let failed = terms_io::News::Failed {
        n: 2,
        error: "no shell".into(),
    };
    assert!(matches!(
        Msg::from(failed),
        Msg::TermIo(terms_io::Msg::News(terms_io::News::Failed { n: 2, error })) if error == "no shell"
    ));
    assert!(matches!(
        Msg::from(link::News::ApiChecked(None)),
        Msg::Link(link::Msg::News(link::News::ApiChecked(None)))
    ));
}

// COMP-5, COMP-6: the command of each child becomes the command of the group for that child.
#[test]
fn the_command_of_each_child_becomes_the_command_of_the_group() {
    let board = board_link::Cmd {
        dir: PathBuf::from("/b"),
        ticket: 3,
        ask: BoardAsk::Poll,
    };
    assert!(matches!(
        Cmd::from(board),
        Cmd::Board(board_link::Cmd { ticket: 3, .. })
    ));
    let dirty = side_chats::Cmd::Dirty {
        dirs: Vec::new(),
        ticket: 4,
    };
    assert!(matches!(
        Cmd::from(dirty),
        Cmd::Forks(side_chats::Cmd::Dirty { ticket: 4, .. })
    ));
    let files = chat_input::Cmd::ListFiles { session: 2 };
    assert!(matches!(
        Cmd::from(files),
        Cmd::ChatInput(chat_input::Cmd::ListFiles { session: 2 })
    ));
    assert!(matches!(Cmd::from(TermCmd::Tell), Cmd::Term(TermCmd::Tell)));
    let started = link::Cmd::StartAgent {
        command: "agent".into(),
        env: Default::default(),
        root: PathBuf::from("/r"),
        log: PathBuf::from("/r/log"),
    };
    assert!(matches!(
        Cmd::from(started),
        Cmd::Link(link::Cmd::StartAgent { .. })
    ));
}
