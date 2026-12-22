//! The messages and the commands of the children of the agent group, wrapped by the group
//! (COMP-5).
use std::path::{Path, PathBuf};

use crate::core::agent::{Cmd, Msg};
use crate::core::board_link::BoardAsk;
use crate::core::chat_input::{Msg as ChatMsg, News};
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
        Msg::Terms(terms_io::Msg::News(terms_io::News::Failed { n: 2, error })) if error == "no shell"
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
    g.update(
        Msg::Link(link::Msg::AskApi {
            question: link::Question::Title { opened, old: None },
            prompt: "which title".into(),
            image: None,
        }),
        now,
    );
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

// COMP-5, ZENDO-2: the group requests wrap the message of their child.
#[test]
fn the_requests_of_the_group_wrap_the_messages_of_the_link_and_of_the_images() {
    let path = PathBuf::from("/tmp/a.png");
    let (env, root, log) = (
        Default::default(),
        PathBuf::from("/r"),
        PathBuf::from("/r/log"),
    );
    let start = Msg::start_agent_for_titles("agent".into(), env, root, log);
    assert!(
        matches!(start, Msg::Link(link::Msg::StartFor { when: link::Need::Titles, command, .. }) if command == "agent")
    );
    assert!(matches!(
        Msg::image_pasted(path, true, false),
        Msg::Images(images::Msg::Pasted {
            api: true,
            sessions: false,
            ..
        })
    ));
}

// COMP-2, COMP-5, ADR 0008, NAMES-16: the root sends a command to the agent, asks in a throwaway
// session, tells that the agent went down and finds the light models through the group, and names
// no type of the link.
#[test]
fn the_requests_of_the_group_wrap_the_messages_of_the_link_to_the_agent() {
    use crate::core::shared::agent::Cmd as AgentCmd;
    use crate::core::shared::profile::Kind;
    let forget = Msg::send(AgentCmd::Forget { key: "k".into() });
    assert!(matches!(forget, Msg::Link(link::Msg::Send(AgentCmd::Forget { key })) if key == "k"));
    let asked = Msg::throwaway("(recap) name 1".into(), "which name".into());
    assert!(
        matches!(asked, Msg::Link(link::Msg::Throwaway { key, text, attach }) if key == "(recap) name 1" && text == "which name" && attach.is_empty())
    );
    assert!(
        matches!(Msg::agent_down("gone".into()), Msg::Link(link::Msg::Down(why)) if why == "gone")
    );
    let find = Msg::find_api(Kind::Codex, Some("mini".into()), Default::default());
    assert!(matches!(
        find,
        Msg::Link(link::Msg::FindApi { kind: Kind::Codex, hints: Some(h), env }) if h == "mini" && env.is_empty()
    ));
}

// COMP-2, COMP-5, NAMES-15, FLOAT-19: the root asks the light model for the name of a session or
// for the title of a float by their facts; the group builds the question of the link.
#[test]
fn the_group_builds_the_questions_for_a_name_and_a_title() {
    let opened = chrono::Local::now();
    let name = Msg::ask_name(2, "c".into(), "name it".into());
    assert!(matches!(
        name,
        Msg::Link(link::Msg::AskApi {
            question: link::Question::Name { n: 2, id },
            prompt,
            image: None,
        }) if id == "c" && prompt == "name it"
    ));
    let title = Msg::ask_title(opened, Some("Old".into()), "title it".into());
    assert!(matches!(
        title,
        Msg::Link(link::Msg::AskApi {
            question: link::Question::Title { opened: at, old: Some(old) },
            prompt,
            image: None,
        }) if at == opened && old == "Old" && prompt == "title it"
    ));
}

// COMP-4, NAMES-16: where no light model answers, the question for a name comes back to the root
// with its prompt, for a throwaway session.
#[test]
fn a_name_that_no_light_model_takes_comes_back_with_its_prompt() {
    use crate::core::agent::{Agent, Out};
    use crate::testing;
    let mut g = Agent::default();
    let outs = g.update(
        Msg::ask_name(0, "c".into(), "name it".into()),
        testing::now(),
    );
    assert!(matches!(
        outs.as_slice(),
        [Out::Unasked { question: link::Question::Name { n: 0, .. }, prompt }] if prompt == "name it"
    ));
}

// COMP-2, COMP-5, ADR 0021, BOARD-9, BOARD-17, BOARD-22, BOARD-37: the root opens the board, tells
// it the sessions, a question of the user, the end of a turn and the quit, and asks for the posts of
// a session through the group, with no message of the board.
#[test]
fn the_requests_of_the_group_wrap_the_messages_of_the_board() {
    let open = Msg::board_open(PathBuf::from("/b"), "zendo".into());
    assert!(
        matches!(open, Msg::Board(board_link::Msg::Open { dir, repo }) if dir.as_path() == Path::new("/b") && repo == "zendo")
    );
    let session = board_link::Session {
        id: 1,
        ready: true,
        ..Default::default()
    };
    let tick = Msg::board_tick(vec![session], true);
    assert!(
        matches!(tick, Msg::Board(board_link::Msg::Tick { sessions, offline: true }) if sessions.len() == 1 && sessions[0].id == 1)
    );
    assert!(matches!(
        Msg::user_asked(),
        Msg::Board(board_link::Msg::UserAsked)
    ));
    assert!(matches!(
        Msg::turn_ended(3),
        Msg::Board(board_link::Msg::TurnEnded(3))
    ));
    assert!(matches!(
        Msg::board_quit(),
        Msg::Board(board_link::Msg::Quit)
    ));
    assert!(matches!(
        Msg::board_context(2, 7),
        Msg::Board(board_link::Msg::Context { n: 2, now: 7 })
    ));
}
