//! The messages and the commands of the children of the agent group, wrapped by the group
//! (COMP-5).
use std::path::PathBuf;

use crate::core::agent::{Cmd, Msg};
use crate::core::board_link::BoardAsk;
use crate::core::chat_input::{Msg as ChatMsg, News};
use crate::core::shared::agent;
use crate::core::terms_io::TermCmd;
use crate::core::{board_link, chat_input, images, jobs, link, recaps, side_chats, terms_io};

// COMP-5, COMP-6: the message of the board, the answer of the side chats, the news of the chat
// inputs, the news of the terminals, the news of the link and the message of the jobs become the
// message of the group for that child.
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
    let none = recaps::News::Input {
        auto: true,
        input: None,
    };
    assert!(matches!(
        Msg::from(jobs::Msg::Read(none)),
        Msg::Jobs(jobs::Msg::Read(recaps::News::Input {
            auto: true,
            input: None
        }))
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
    assert!(matches!(
        Cmd::from(TermCmd::Tell { ticket: 1 }),
        Cmd::Term(TermCmd::Tell { ticket: 1 })
    ));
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
    let read = jobs::Cmd::Recaps(recaps::Cmd::Input {
        candidates: Vec::new(),
        auto: false,
    });
    assert!(matches!(
        Cmd::from(read),
        Cmd::Jobs(jobs::Cmd::Recaps(recaps::Cmd::Input { auto: false, .. }))
    ));
}

// COMP-5, FLOAT-19, NAMES-15: the root asks the light model by name, and the group tells that the
// question for the title of a float has no answer yet.
#[test]
fn the_group_names_the_open_question_for_a_title() {
    use crate::core::agent::Agent;
    use crate::core::shared::agent::api::Api;
    use crate::testing;
    let (mut g, now, opened) = (Agent::default(), testing::now(), chrono::Local::now());
    let api = || Api {
        path: "claude".into(),
        model: "haiku".into(),
        effort: None,
        env: Default::default(),
    };
    g.update(
        Msg::from(link::News::ApiFound {
            names: Some(api()),
            hints: None,
        }),
        now,
    );
    g.update(Msg::from(link::News::ApiChecked(Some(api()))), now);
    assert!(!g.title_asked(opened));
    g.update(Msg::ask_title(opened, None, "which title".into()), now);
    assert!(g.title_asked(opened));
    assert!(!g.title_asked(opened + chrono::Duration::seconds(1)));
    g.update(
        Msg::from(link::News::Answer {
            question: link::Question::Title { opened, old: None },
            result: Ok("T".into()),
        }),
        now,
    );
    assert!(!g.title_asked(opened));
}

// COMP-5: each constructor of the group wraps the message of its child.
#[test]
fn the_constructors_wrap_the_messages_of_the_link_and_of_the_images() {
    let path = PathBuf::from("/tmp/a.png");
    assert!(matches!(
        Msg::send(agent::Cmd::Forget { key: "k".into() }),
        Msg::Link(link::Msg::Send(agent::Cmd::Forget { .. }))
    ));
    assert!(
        matches!(Msg::agent_down("gone".into()), Msg::Link(link::Msg::Down(why)) if why == "gone")
    );
    assert!(
        matches!(Msg::throwaway("k".into(), "t".into()), Msg::Link(link::Msg::Throwaway { key, text, attach }) if key == "k" && text == "t" && attach.is_empty())
    );
    assert!(matches!(
        Msg::ask_name(2, "s".into(), "p".into()),
        Msg::Link(link::Msg::AskApi {
            question: link::Question::Name { n: 2, .. },
            image: None,
            ..
        })
    ));
    assert!(matches!(
        Msg::image_pasted(path, true, false),
        Msg::Images(images::Msg::Pasted {
            api: true,
            sessions: false,
            ..
        })
    ));
}
