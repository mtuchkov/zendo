//! The messages and the commands of the children of the agent group, wrapped by the group
//! (COMP-5).
use crate::core::agent::conversation;
use crate::core::shared::agent::{Cmd as AgentCmd, Launch};
use crate::core::shared::board::BoardNews;
use crate::core::times;
use std::path::{Path, PathBuf};

use crate::core::agent::connection::link;
use crate::core::agent::conversation::chat_input::{Msg as ChatMsg, News};
use crate::core::agent::sessions::board_link::BoardAsk;
use crate::core::agent::sessions::terms_io::TermCmd;
use crate::core::agent::sessions::{self, board_link, side_chats, terms_io};
use crate::core::agent::{Cmd, FilesListed, LightModel as AgentNews, Msg, RecapRead, connection};
use crate::core::agent::{conversation::chat_input, conversation::images};
use zendo_test_support::testing;

// COMP-5, COMP-6: the message of the board, the answer of the side chats, the news of the chat
// inputs, the news of the terminals, the news of the link and the message of the jobs become the
// message of the group for that child.
#[test]
fn the_answers_of_each_child_become_the_message_of_the_group() {
    assert!(matches!(
        Msg::from(BoardNews::Stirred(vec!["a".to_string()])),
        Msg::Sessions(sessions::Msg::Board(board_link::Msg::News(BoardNews::Stirred(alive)))) if alive == ["a"]
    ));
    assert!(matches!(
        Msg::from(side_chats::Told::Failed { ticket: 2 }),
        Msg::Sessions(sessions::Msg::Sides(side_chats::Msg::Told(
            side_chats::Told::Failed { ticket: 2 }
        )))
    ));
    let listed = FilesListed::listed(1, vec![PathBuf::from("a.md")]);
    let Msg::FilesListed(listed) = Msg::from(listed) else {
        panic!("the list of the files is its own answer")
    };
    assert!(matches!(
        listed.into_msg(),
        Msg::Conversation(conversation::Msg::Chat(ChatMsg::News(News::FilesListed {
            session: 1,
            ..
        })))
    ));
    let failed = terms_io::News::Failed {
        n: 2,
        error: "no shell".into(),
    };
    assert!(matches!(
        Msg::from(failed),
        Msg::Sessions(sessions::Msg::Terms(terms_io::Msg::News(terms_io::News::Failed { n: 2, error }))) if error == "no shell"
    ));
    assert!(matches!(
        Msg::from(AgentNews::checked(None)),
        Msg::LightModel(news) if news == AgentNews::checked(None)
    ));
    assert!(matches!(
        Msg::from(RecapRead::read(true, None)),
        Msg::RecapRead(read) if read == RecapRead::read(true, None)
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
    let forget = AgentCmd::Forget { key: "k".into() };
    assert!(matches!(Cmd::from(forget), Cmd::Send(_)));
}

// COMP-5, FLOAT-19, NAMES-15: the root asks the light model by name, and the group tells that the
// question for the title of a float has no answer yet.
#[test]
fn the_group_names_the_open_question_for_a_title() {
    use crate::core::agent::Agent;
    use crate::core::shared::agent::api::Api;

    let (mut g, now, opened) = (Agent::default(), times::now(), testing::clock().1);
    let api = || Api {
        path: "claude".into(),
        model: "haiku".into(),
        effort: None,
        env: Default::default(),
    };
    g.update(Msg::from(AgentNews::found(Some(api()), None)), now);
    g.update(Msg::from(AgentNews::checked(Some(api()))), now);
    assert!(!g.asks_title(opened));
    g.update(
        Msg::Connection(connection::Msg::Link(link::Msg::AskApi {
            question: link::Question::Title { opened, old: None },
            prompt: "which title".into(),
            image: None,
        })),
        now,
    );
    assert!(g.asks_title(opened));
    assert!(!g.asks_title(opened + chrono::Duration::seconds(1)));
    g.update(
        Msg::from(AgentNews::answer(
            link::Question::Title { opened, old: None },
            Ok("T".into()),
        )),
        now,
    );
    assert!(!g.asks_title(opened));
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
        matches!(start, Msg::Connection(connection::Msg::Link(link::Msg::StartFor { when: link::Need::Titles, command, .. })) if command == "agent")
    );
    assert!(matches!(
        Msg::image_pasted(path.clone()),
        Msg::Conversation(conversation::Msg::Images(images::Msg::Pasted(p))) if p == path
    ));
}

// COMP-2, COMP-5, ADR 0008: the root sends a command to the agent, tells that the agent went down
// and finds the light models through the group, and names no type of the link.
#[test]
fn the_requests_of_the_group_wrap_the_messages_of_the_link_to_the_agent() {
    use crate::core::shared::agent::Cmd as AgentCmd;
    use crate::core::shared::profile::Kind;
    let forget = Msg::send(AgentCmd::Forget { key: "k".into() });
    assert!(
        matches!(forget, Msg::Connection(connection::Msg::Link(link::Msg::Send(AgentCmd::Forget { key }))) if key == "k")
    );
    assert!(
        matches!(Msg::agent_down("gone".into()), Msg::Connection(connection::Msg::Link(link::Msg::Down(why))) if why == "gone")
    );
    let find = Msg::find_api(Kind::Codex, Some("mini".into()), Default::default());
    assert!(matches!(
        find,
        Msg::Connection(connection::Msg::Link(link::Msg::FindApi { kind: Kind::Codex, hints: Some(h), env })) if h == "mini" && env.is_empty()
    ));
}

// COMP-2, COMP-5, NAMES-15, FLOAT-19: the root asks the light model for the name of a session or
// for the title of a float by their facts; the group builds the question of the link.
#[test]
fn the_group_builds_the_questions_for_a_name_and_a_title() {
    let opened = testing::clock().1;
    let name = Msg::ask_name(2, "c".into(), "name it".into());
    assert!(matches!(
        name,
        Msg::Connection(connection::Msg::Link(link::Msg::AskApi {
            question: link::Question::Name { n: 2, id },
            prompt,
            image: None,
        })) if id == "c" && prompt == "name it"
    ));
    let title = Msg::ask_title(opened, Some("Old".into()), "title it".into());
    assert!(matches!(
        title,
        Msg::Connection(connection::Msg::Link(link::Msg::AskApi {
            question: link::Question::Title { opened: at, old: Some(old) },
            prompt,
            image: None,
        })) if at == opened && old == "Old" && prompt == "title it"
    ));
}

// COMP-2, COMP-5, ADR 0021, BOARD-9, BOARD-17, BOARD-22, BOARD-37: the root opens the board, tells
// it a question of the user, the end of a turn and the quit, and asks for the posts of a session
// through the group, with no message of the board.
#[test]
fn the_requests_of_the_group_wrap_the_messages_of_the_board() {
    let open = Msg::board_open(PathBuf::from("/b"), "zendo".into());
    assert!(
        matches!(open, Msg::Sessions(sessions::Msg::Board(board_link::Msg::Open { dir, repo })) if dir.as_path() == Path::new("/b") && repo == "zendo")
    );
    assert!(matches!(
        Msg::user_asked(),
        Msg::Sessions(sessions::Msg::Board(board_link::Msg::UserAsked))
    ));
    assert!(matches!(
        Msg::turn_ended(3),
        Msg::Sessions(sessions::Msg::Board(board_link::Msg::TurnEnded(3)))
    ));
    assert!(matches!(
        Msg::board_quit(),
        Msg::Sessions(sessions::Msg::Board(board_link::Msg::Quit))
    ));
    assert!(matches!(
        Msg::board_context(2, 7),
        Msg::Sessions(sessions::Msg::Board(board_link::Msg::Context {
            n: 2,
            now: 7
        }))
    ));
}

// PILLAR-4, COMP-6, ADR 0043: the runtime answers the light model with the answer type of that
// effect, built by its constructors, and the group gives each answer to the link.
#[test]
fn the_news_of_the_light_model_reach_the_link() {
    use crate::core::agent::{Agent, LightModel, Out};
    use crate::core::shared::agent::api::{Api, Asked};

    let (mut g, now, opened) = (Agent::default(), times::now(), testing::clock().1);
    let api = Api {
        path: "claude".into(),
        model: "haiku".into(),
        effort: None,
        env: Default::default(),
    };
    let found = g.update(Msg::from(LightModel::found(Some(api.clone()), None)), now);
    assert!(
        found
            .iter()
            .any(|o| matches!(o, Out::Light { checking: true, .. })),
        "{found:?}"
    );
    let checked = g.update(Msg::from(LightModel::checked(Some(api))), now);
    assert!(
        matches!(&checked[..], [Out::Light { api: Some(a), checking: false }] if a.model == "haiku"),
        "{checked:?}"
    );
    g.update(Msg::ask_title(opened, None, "which title".into()), now);
    assert!(g.asks_title(opened));
    let title = Asked::Title { opened, old: None };
    let answered = g.update(Msg::from(LightModel::answer(title, Ok("T".into()))), now);
    assert!(!g.asks_title(opened));
    assert!(
        matches!(&answered[..], [Out::Titled { answer, .. }] if answer == "T"),
        "{answered:?}"
    );
}

// PILLAR-4, ZENDO-2, ADR 0008: the runtime reads the start of the agent, the command for the agent
// process and the question for the light model from the command of the group, as plain data.
#[test]
fn the_runtime_reads_the_plain_data_of_a_command_of_the_link() {
    use crate::core::shared::agent::{self, api::Find, api::Light};
    use crate::core::shared::profile::Kind;

    let launch = Launch {
        command: "agent".into(),
        env: Default::default(),
        root: PathBuf::from("/r"),
        log: PathBuf::from("/r/log"),
    };
    let start = Cmd::Launch(launch.clone());
    assert_eq!(start.launch(), Some(&launch));
    assert!(start.to_agent().is_none() && start.light().is_none());
    let forget = Cmd::from(agent::Cmd::Forget { key: "k".into() });
    assert!(matches!(forget.to_agent(), Some(agent::Cmd::Forget { key }) if key == "k"));
    assert!(matches!(forget.into_agent(), Ok(agent::Cmd::Forget { .. })));
    assert!(start.into_agent().is_err());
    let find = Light::Find(Find {
        kind: Kind::Claude,
        names: None,
        hints: None,
        env: Default::default(),
    });
    let light = Cmd::from(find);
    assert!(matches!(light.light(), Some(Light::Find(_))));
    assert!(!light.light().is_some_and(Light::takes_time));
}
