//! The agent group without the root (COMP-4, COMP-7, COMP-8): the out-messages that one child
//! gives another stay in the group.
use super::{Agent, Cmd, Msg, Out, Start, support};
use crate::core::agent::background_work::jobs::{self, RecapJob};
use crate::core::agent::background_work::{self as work, recaps};
use crate::core::agent::connection::link;
use crate::core::agent::conversation;
use crate::core::agent::conversation::ComposerMsg;
use crate::core::agent::conversation::chat_input::Msg as ChatMsg;
use crate::core::agent::{
    LightModel as AgentNews, RecapRead, connection, conversation::hold, conversation::images,
    conversation::transcript,
};
use crate::core::app;
use crate::core::shared::Programs;
use crate::core::shared::RecapInput;
use crate::core::shared::agent;
use crate::core::shared::agent::api::{Api, Light};
use crate::core::shared::agent::{Attachment, JobsOut};
use crate::core::shared::board::BOARD_REQUEST;
use crate::core::shared::board::{self, BoardNews};
use crate::core::shared::input_out::InputOut;
use crate::core::shared::profile::Kind;
use crate::core::shared::session::{TERMINALS, TermCmd, TermNews};
use crate::core::shared::shown::AgentShown;
use crate::core::shared::{Ask, Item, Outgoing};
use crate::core::times;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;
use zendo_test_support::testing;

// COMP-7, CLAUDE-37, CLAUDE-38, CLAUDE-47: the name of a pasted image goes from the link to the chip
// of the chat input of the session where the user pasted it, with no message to the root; the input
// of another session does not change.
#[test]
fn the_name_of_an_image_reaches_its_chip_in_the_group() {
    let (mut g, path) = (Agent::default(), PathBuf::from("/tmp/a.png"));
    let chip = ComposerMsg::AddChip {
        base: "Image #1".into(),
        context: None,
        attach: Some(Attachment::Image(path.clone())),
        at_end: false,
    };
    g.update(Msg::input(2, chip), times::now());
    g.update(
        Msg::input(0, ComposerMsg::TypeStr("other".into())),
        times::now(),
    );
    let answer = AgentNews::answer(link::Question::Image(path), Ok("red car".into()));
    let out = g.update(Msg::from(answer), times::now());
    assert!(out.is_empty(), "{out:?}");
    assert_eq!(g.chip_labels(2), ["⟦Image: red car⟧"]);
    assert_eq!(g.input_text(0), "other");
}

// COMP-7, COMP-8, HANDOFF-3, HANDOFF-6, HANDOFF-11: a held turn that ends ends the hold; a stopped
// turn that does not end in time stops the thread, puts the queue back and starts Claude Code,
// then says so.
#[test]
fn the_waiting_view_and_the_transcript_talk_in_the_group() {
    let (mut g, t0) = (Agent::default(), testing::now());
    let (key, at0) = (app::session_key(0), times::at(t0));
    g.conversation
        .update(conversation::Msg::hold_start(0, t0), times::at(t0));
    let out = g.update(
        support::to_thread(transcript::Msg::TurnEnd {
            key: key.clone(),
            stop: "end_turn".into(),
            held: true,
        }),
        at0,
    );
    assert!(
        matches!(
            &out[..],
            [
                Out::Answered { n: None, .. },
                Out::Reload,
                Out::StartCli {
                    n: 0,
                    stopped: false
                },
                // The hold ended: the root keeps the facts that choose a receiver (D-R1-2).
                Out::Shown(AgentShown { held: false, .. })
            ]
        ),
        "{out:?}"
    );
    assert!(g.hold().is_none());
    g.conversation
        .update(conversation::Msg::hold_start(0, t0), times::at(t0));
    g.conversation
        .update(conversation::Msg::hold_again(t0), times::at(t0));
    support::transcript(
        &mut g,
        transcript::Msg::Send {
            key: key.clone(),
            out: question("q"),
            known: None,
        },
        at0,
    );
    let out = g.update(
        Msg::Conversation(conversation::Msg::Hold(hold::Msg::Tick(
            t0 + Duration::from_secs(6),
        ))),
        at0,
    );
    assert!(
        matches!(
            &out[..],
            [
                Out::StartCli {
                    n: 0,
                    stopped: true
                },
                Out::Flash(_),
                Out::Shown(AgentShown { held: false, .. })
            ]
        ),
        "{out:?}"
    );
    assert!(
        g.threads()
            .get(&key)
            .is_some_and(|t| t.busy.is_none() && t.dropped)
    );
}

/// The question `q` as it goes to the agent.
fn question(q: &str) -> Outgoing {
    Outgoing {
        question: q.into(),
        text: String::new(),
        attach: Vec::new(),
        reads: Vec::new(),
        sent: None,
        command: false,
        n: 1,
        fresh: false,
        instructions: None,
    }
}

/// A group whose agent runs.
fn running() -> Agent {
    let mut g = Agent::default();
    let start = link::Msg::Start {
        command: "agent".into(),
        env: Default::default(),
        root: "/r".into(),
        log: "/r/log".into(),
    };
    g.update(Msg::Connection(connection::Msg::Link(start)), times::now());
    g
}

/// The commands for the agent among the outs of the group.
fn agent_commands(outs: Vec<Out>) -> Vec<agent::Cmd> {
    outs.into_iter()
        .filter_map(|o| {
            if let Out::LinkAsk(Cmd::Send(c)) = o {
                Some(c)
            } else {
                None
            }
        })
        .collect()
}

/// A question of the agent, or of the board, with `request`, in the thread of session 0.
fn asked(g: &mut Agent, request: u64) {
    let q = agent::Question {
        field: "f".into(),
        text: "which".into(),
        choices: vec![("1".into(), "one".into())],
        many: false,
        other: None,
    };
    let item = Item::Question(Box::new(Ask::new(request, vec![q])));
    g.update(
        support::to_thread(transcript::Msg::Item {
            key: app::session_key(0),
            item,
        }),
        times::now(),
    );
}

// COMP-7, ACT-4, BOARD-10: the answer to a question of the board goes to the board alone; the
// answer to a question of the agent goes to the agent.
#[test]
fn an_answer_goes_to_the_board_or_to_the_agent() {
    let mut g = running();
    let answer = |g: &mut Agent| {
        g.update(
            support::to_thread(transcript::Msg::Choose {
                key: app::session_key(0),
                choice: transcript::Choice::Answer(String::new()),
            }),
            times::now(),
        )
    };
    asked(&mut g, BOARD_REQUEST + 1);
    assert!(
        agent_commands(answer(&mut g)).is_empty(),
        "the board took it"
    );
    asked(&mut g, 7);
    assert!(matches!(
        &agent_commands(answer(&mut g))[..],
        [agent::Cmd::Reply {
            request: 7,
            picks: Some(_)
        }]
    ));
}

// COMP-7, HANDOFF-4, NAMES-12, CLAUDE-37: the hold stops the turn through the link; the name model
// is set before the prompt that names an image.
#[test]
fn the_group_asks_the_agent_in_order() {
    let (mut g, t0) = (running(), testing::now());
    g.conversation
        .update(conversation::Msg::hold_start(0, t0), times::at(t0));
    let sent = agent_commands(g.update(
        Msg::Conversation(conversation::Msg::Hold(hold::Msg::Again(t0))),
        times::at(t0),
    ));
    assert!(matches!(&sent[..], [agent::Cmd::Cancel { key }] if *key == app::session_key(0)));
    let images = link::Msg::Ready {
        name: "claude".into(),
        images: true,
        fork: true,
        instructions: true,
    };
    let mut sent = agent_commands(g.update(
        Msg::Connection(connection::Msg::Link(images)),
        times::at(t0),
    ));
    sent.extend(agent_commands(g.update(
        Msg::Connection(connection::Msg::Link(link::Msg::NameModel(Some(
            "light".into(),
        )))),
        times::at(t0),
    )));
    sent.extend(agent_commands(
        g.update(Msg::image_pasted("/tmp/a.png".into()), times::at(t0)),
    ));
    assert!(
        matches!(&sent[..], [agent::Cmd::Model { model, .. }, agent::Cmd::Prompt { .. }] if model == "light")
    );
}

/// A light model of the machine.
fn api() -> Api {
    Api {
        path: "claude".into(),
        model: "haiku".into(),
        effort: None,
        env: Default::default(),
    }
}

// COMP-3, COMP-6, NAMES-15, NAMES-19, REKEY-6, NAMES-10, FLOAT-19: the link tells the root in the
// outs of the group: its commands as commands of the group, the search for the light models with
// the commands of the root, the light model of the key hints, an error of the light model, and the
// answers for a name and a title.
#[test]
fn the_link_tells_the_root_in_the_outs_of_the_group() {
    let (mut g, t0) = (Agent::default(), testing::now());
    let find = link::Msg::FindApi {
        kind: Kind::Claude,
        hints: None,
        env: Default::default(),
    };
    let out = g.update(Msg::Connection(connection::Msg::Link(find)), times::at(t0));
    assert!(
        matches!(&out[..], [Out::Ask(Cmd::Light(Light::Find(_)))]),
        "{out:?}"
    );
    let found = AgentNews::found(Some(api()), Some(api()));
    let out = g.update(Msg::from(found), times::at(t0));
    assert!(
        matches!(
            &out[..],
            [
                Out::LinkAsk(Cmd::Light(Light::Check(_))),
                Out::Hints(Some(_)),
                Out::Light {
                    api: None,
                    checking: true
                }
            ]
        ),
        "{out:?}"
    );
    g.update(Msg::from(AgentNews::checked(Some(api()))), times::at(t0));
    let opened = testing::clock().1;
    let named = AgentNews::answer(
        link::Question::Name {
            n: 0,
            id: "s".into(),
        },
        Err("down".into()),
    );
    let titled = AgentNews::answer(
        link::Question::Title { opened, old: None },
        Ok("A title".into()),
    );
    let mut out = g.update(Msg::from(named), times::at(t0));
    out.extend(g.update(Msg::from(titled), times::at(t0)));
    assert!(
        matches!(
            &out[..],
            [
                Out::Flash(error),
                Out::Named { n: 0, id, answer },
                Out::Titled { opened: o, old: None, answer: title }
            ] if error.contains("down") && id == "s" && answer.is_empty() && *o == opened && title == "A title"
        ),
        "{out:?}"
    );
}

// COMP-7, CLAUDE-37, CLAUDE-38, CLAUDE-39: the end of the throwaway session that names a pasted
// image goes at the agent, and its name reaches the chip of the image in the group.
#[test]
fn a_throwaway_session_names_a_pasted_image_in_the_group() {
    let (mut g, t0, path) = (running(), testing::now(), PathBuf::from("/tmp/a.png"));
    g.conversation.update(
        conversation::Msg::Chat(ChatMsg::Input {
            session: 0,
            msg: ComposerMsg::AddChip {
                base: "Image #1".into(),
                context: None,
                attach: Some(Attachment::Image(path.clone())),
                at_end: false,
            },
        }),
        times::now(),
    );
    let ready = link::Msg::Ready {
        name: "claude".into(),
        images: true,
        fork: true,
        instructions: true,
    };
    g.update(Msg::Connection(connection::Msg::Link(ready)), times::at(t0));
    let sent = agent_commands(g.update(Msg::image_pasted(path), times::at(t0)));
    let [agent::Cmd::Prompt { key, .. }] = &sent[..] else {
        panic!("the prompt of the image: {sent:?}")
    };
    assert!(
        !g.chip_labels(0)[0].contains("red car"),
        "the name waits for the session"
    );
    let text = images::Msg::Text {
        key: key.clone(),
        text: "red car".into(),
    };
    g.update(
        Msg::Conversation(conversation::Msg::Images(text)),
        times::at(t0),
    );
    let ended = images::Msg::Ended {
        key: key.clone(),
        ok: true,
    };
    let sent = agent_commands(g.update(
        Msg::Conversation(conversation::Msg::Images(ended)),
        times::at(t0),
    ));
    assert!(
        matches!(&sent[..], [agent::Cmd::Forget { key: k }] if k == key),
        "{sent:?}"
    );
    assert_eq!(g.chip_labels(0)[0], "⟦Image: red car⟧");
    // The session of the name went: its end again forgets nothing.
    let again = images::Msg::Ended {
        key: key.clone(),
        ok: true,
    };
    let sent = agent_commands(g.update(
        Msg::Conversation(conversation::Msg::Images(again)),
        times::at(t0),
    ));
    assert!(sent.is_empty(), "{sent:?}");
}

// COMP-7, ADR 0008: the throwaway session of a job that ended goes at the agent; the end of the
// job stays in the pillar, and a recap with no answer tells the root nothing.
#[test]
fn a_job_that_ended_forgets_its_session() {
    let mut g = running();
    let job = RecapJob {
        rel: "a.md".into(),
        ..Default::default()
    };
    g.update(
        Msg::Work(work::Msg::Jobs(jobs::Msg::Start {
            key: "(recap) a.md".into(),
            job: Box::new(job),
        })),
        times::now(),
    );
    let end = agent::Event::TurnEnd {
        key: "(recap) a.md".into(),
        stop: "end".into(),
    };
    let out = g.update(Msg::from(end), times::now());
    assert!(matches!(&out[..], [Out::LinkAsk(_)]), "{out:?}");
    assert!(
        matches!(&agent_commands(out)[..], [agent::Cmd::Forget { key }] if key == "(recap) a.md")
    );
}

// COMP-6, COMP-7, WORK-9, ADR 0008: the group gives the jobs what its link tells of the agent, so
// the input of a recap starts the recap only while the agent runs with its name told; the read of
// the input goes up as the command of the jobs, which the root wraps.
#[test]
fn the_input_of_a_recap_starts_it_only_while_the_agent_is_up() {
    let (mut g, now) = (running(), testing::now());
    let next = || Msg::Work(work::Msg::Jobs(jobs::Msg::Recaps(recaps::Msg::Next)));
    let ask = recaps::Msg::Ask {
        rel: "a.md".into(),
        offline: false,
    };
    g.update(
        Msg::Work(work::Msg::Jobs(jobs::Msg::Recaps(ask))),
        times::at(now),
    );
    let read = g.update(next(), times::at(now));
    assert!(
        matches!(&read[..], [Out::Ask(Cmd::ReadRecap { auto: false, .. })]),
        "{read:?}"
    );
    let came = || {
        let input = RecapInput {
            rel: "a.md".into(),
            ..Default::default()
        };
        Msg::from(RecapRead::read(false, Some(input)))
    };
    assert!(
        g.update(came(), times::at(now)).is_empty(),
        "no name told yet"
    );
    let ready = link::Msg::Ready {
        name: "claude".into(),
        images: false,
        fork: false,
        instructions: true,
    };
    g.update(
        Msg::Connection(connection::Msg::Link(ready)),
        times::at(now),
    );
    g.update(next(), times::at(now));
    let start = g.update(came(), times::at(now));
    assert!(
        matches!(&start[..], [Out::Jobs(JobsOut::RecapStart { input, auto: false })] if input.rel == "a.md"),
        "{start:?}"
    );
}

// COMP-3, COMP-7, MODEL-7: the group lays in the transcript the rows that the view asks for, and
// tells the root nothing of it.
#[test]
fn the_group_lays_the_rows_that_the_view_asks_for() {
    let (mut g, now) = (Agent::default(), testing::now());
    // Wide chars: the count has fewer rows than the guess by bytes, so a round that lays the
    // window lets in items above it that the round did not lay.
    let text = "字".repeat(300);
    let items = (0..30).map(|_| Item::Agent(text.clone()));
    support::items(&mut g, "a", items, times::at(now));
    g.update(
        support::to_thread(transcript::Msg::Budget {
            key: "a".into(),
            bytes: 0,
        }),
        times::at(now),
    );
    g.update(
        support::to_thread(transcript::Msg::Fit {
            key: "a".into(),
            width: 40,
        }),
        times::at(now),
    );
    let moves = |g: &Agent| g.threads().get("a").map(|t| t.laid().moves());
    let before = moves(&g);
    let fit = Msg::view_fit("a".into(), (40, 20), false, times::now());
    let out = g.update(fit, times::at(now));
    assert!(out.is_empty(), "{out:?}");
    assert_ne!(moves(&g), before, "the rows of the view are laid");
    // The view got `Settled` after each round and laid its window to the end: the same fit again
    // lays nothing.
    let laid = moves(&g);
    let fit = Msg::view_fit("a".into(), (40, 20), false, times::now());
    g.update(fit, times::at(now));
    assert_eq!(
        moves(&g),
        laid,
        "the rounds of the first fit were all answered"
    );
}

// COMP-7, FORK-10, ASK-1: an edit of a fork inside its worktree goes from the side chats to the
// agent in the group, with the choice that allows it once; the root hears nothing of it.
#[test]
fn an_edit_inside_a_fork_goes_to_the_agent_in_the_group() {
    use crate::core::shared::agent::{ForkEdit, ForkTold as Told};
    let mut g = running();
    let choice = |id: &str, always| agent::Choice {
        id: id.into(),
        name: id.into(),
        allow: true,
        always,
    };
    let edit = ForkEdit {
        key: "(fork 0-1)".into(),
        request: 4,
        title: "Edit".into(),
        choices: vec![choice("always", true), choice("once", false)],
        tree: "/r/.worktrees/0-1".into(),
        paths: Vec::new(),
        blind: false,
    };
    let out = g.update(
        Msg::from(Told::Edit {
            edit: Box::new(edit),
            outside: false,
        }),
        times::now(),
    );
    assert!(out.iter().all(|o| matches!(o, Out::LinkAsk(_))), "{out:?}");
    assert!(
        matches!(&agent_commands(out)[..], [agent::Cmd::Answer { request: 4, option: Some(o) }] if o == "once")
    );
}

// COMP-7, CLAUDE-52: the line of the chip window of an input, that its file opens in the program
// of the system, goes from the chat input up to the root as a line of the group, as it is.
#[test]
fn an_open_outside_goes_up_as_a_line_of_the_chip_window() {
    use crate::core::agent::conversation::chat_input::Cmd as ChatCmd;
    use crate::core::shared::disk::Opened;
    let (mut g, at) = (Agent::default(), testing::now());
    let click = || Msg::chip_click_message(0, "@/repo/a.png".into());
    g.update(click(), times::at(at));
    let asked = g.update(click(), times::at(at));
    let Some(Out::Ask(super::Cmd::ChatInput(ChatCmd::OpenChip { ticket, label, .. }))) =
        asked.into_iter().next()
    else {
        panic!("the chip asks for its file")
    };
    let out = g.update(
        Msg::from(super::ChipOpened::opened(0, ticket, label, Opened::Outside)),
        times::at(at),
    );
    assert!(
        matches!(&out[..], [Out::ChipFlash(text)] if text.contains("opens in the program of the system")),
        "{out:?}"
    );
}

// COMP-6, TERM-12, TERM-37: a command of the terminals goes up as the command of the group for the
// terminals, which the root puts in the part of the terminals; a command of `PutInto` goes up the
// same way.
#[test]
fn a_command_of_the_terminals_goes_up_as_a_command_of_the_group() {
    let mut g = Agent::default();
    let open = Msg::term_open_shell(0, PathBuf::from("/repo"));
    let out = g.update(open, times::now());
    assert!(
        matches!(
            &out[..],
            [Out::TermsAsk(Cmd::Term(TermCmd::OpenShell { i: 0, .. }))]
        ),
        "{out:?}"
    );
    let out = g.update(Msg::term_put_into(0, "ls".into(), true), times::now());
    assert!(
        matches!(
            &out[..],
            [Out::TermsAsk(Cmd::Term(TermCmd::Put {
                i: 0,
                run: true,
                ..
            }))]
        ),
        "{out:?}"
    );
}

// COMP-3, COMP-7, TERM-1, TERM-12, TERM-51, TERM-54: the choice of a terminal tells the root what
// to show in the outs of the group, in their order: the terminal and then the command for it, the
// chat of an agent session and then the full screen, and the line for the status bar when no new
// terminal can open.
#[test]
fn the_choice_of_a_terminal_tells_the_root_in_the_outs_of_the_group() {
    let mut g = Agent::default();
    let out = g.update(Msg::term_put("ls".into(), true), times::now());
    assert!(
        matches!(&out[..], [Out::OpenTerminal(0), Out::ThenPut { i: 0, command, run: true }] if command == "ls"),
        "{out:?}"
    );
    g.update(Msg::term_view(Some(0)), times::now());
    let out = g.update(Msg::term_step_full(true), times::now());
    assert!(
        matches!(&out[..], [Out::ShowSession(1), Out::ThenFull(1)]),
        "{out:?}"
    );
    for i in 1..TERMINALS {
        let root = PathBuf::from("/repo");
        g.update(Msg::term_open_shell(i, root), times::now());
    }
    let out = g.update(Msg::term_new(), times::now());
    assert!(
        matches!(&out[..], [Out::TermFlash(text)] if text == "all 4 [>] terminals are open"),
        "{out:?}"
    );
}

// COMP-3, COMMAND-2, FORK-20, CLIMSG-1, SESSIONS-12: what the terminals say goes up to the root in
// its order: the messages of Claude Code and then the ends, a program that did not start, and the
// slot of the terminal of a fork.
#[test]
fn what_the_terminals_say_goes_up_to_the_root() {
    use crate::core::shared::session::{Message, News};
    let mut g = Agent::default();
    let news = News {
        ended: vec![2],
        messages: vec![(2, Message::Text("the parser".into()))],
        ..News::default()
    };
    let out = g.update(Msg::from(TermNews::Terms(Box::new(news))), times::now());
    assert!(
        matches!(&out[..], [Out::CliMessage(2, Message::Text(text)), Out::CliEnded(2)] if text == "the parser"),
        "{out:?}"
    );
    let failed = TermNews::Failed {
        n: 3,
        error: "no shell".into(),
    };
    let out = g.update(Msg::from(failed), times::now());
    assert!(
        matches!(&out[..], [Out::CliFailed { n: 3, error }] if error == "no shell"),
        "{out:?}"
    );
    let out = g.update(Msg::term_fork_slot(7, None), times::now());
    assert!(matches!(&out[..], [Out::ForkSlot(Some(_))]), "{out:?}");
}

// COMP-3, COMP-7 (#316): the news of a thread whose late turn the chat ended, and the late event of
// a side chat that the user closed, are for the group alone: the root is told nothing of them.
#[test]
fn the_late_outs_stay_in_the_group() {
    use crate::core::agent::conversation::transcript::Msg as T;
    let mut g = running();
    let key = app::session_key(0);
    g.update(
        support::to_thread(T::Late { key: key.clone() }),
        times::now(),
    );
    let news = g.update(support::to_thread(T::News { key }), times::now());
    assert!(news.is_empty(), "{news:?}");
    let late = agent::Event::Text {
        key: "(side 0-1)".into(),
        text: "late".into(),
    };
    let told = g.update(Msg::from(late), times::now());
    assert!(told.is_empty(), "{told:?}");
}

// COMP-3, COMP-7, ASIDE-12 (#316): the group lifts what the side chats tell and the root hears
// into outs of its own, and keeps the rest: a tab that opens, a notice that a session takes, and a
// tab that closes, which the group alone hears.
#[test]
fn the_group_lifts_what_the_side_chats_tell() {
    let mut g = running();
    let opened = g.update(Msg::side_open(0), times::now());
    let key = match &opened[..] {
        [Out::SideOpened { key, .. }] => key.clone(),
        other => panic!("{other:?}"),
    };
    let tell = Msg::side_tell(0, "hello".into());
    assert!(g.update(tell, times::now()).is_empty());
    let told = g.update(Msg::side_take_tells(0), times::now());
    assert!(
        matches!(&told[..], [Out::SideTells(t)] if t == &["hello".to_string()]),
        "{told:?}"
    );
    let closed = g.update(Msg::side_close(key), times::now());
    assert!(closed.is_empty(), "{closed:?}");
}

// COMP-3, COMP-7 (#316): what the transcript tells and the root does comes up as outs of the group:
// the turn that ends tells the root, and the questions of a thread of a side chat go back.
#[test]
fn the_group_lifts_what_the_transcript_tells() {
    use crate::core::agent::conversation::transcript::Msg as T;
    let mut g = running();
    let key = app::session_key(0);
    g.update(support::to_thread(T::Open(key.clone())), times::now());
    let end = T::TurnEnd {
        key: key.clone(),
        stop: "end_turn".into(),
        held: false,
    };
    let out = g.update(support::to_thread(end), times::now());
    assert!(
        out.iter().any(
            |o| matches!(o, Out::TurnEnded { key: k, stop, .. } if *k == key && stop == "end_turn")
        ),
        "{out:?}"
    );
}

// FLOAT-18, FLOAT-19, NAMES-16, ZENDO-2 (#314): the link decides whether the agent starts for a
// title: not while it runs, and not after it went down.
#[test]
fn the_link_starts_the_agent_for_a_title_only_when_it_serves_one() {
    let (mut g, now) = (Agent::default(), times::now());
    let start = || {
        Msg::start_agent_for_titles(
            "agent".into(),
            Default::default(),
            "/r".into(),
            "/r/log".into(),
        )
    };
    let starts = |out: Vec<Out>| {
        out.iter()
            .filter(|o| matches!(o, Out::LinkAsk(Cmd::Launch(_))))
            .count()
    };
    assert_eq!(
        starts(g.update(start(), now)),
        1,
        "no light model answers, and the agent is not down"
    );
    assert_eq!(starts(g.update(start(), now)), 0, "it runs");
    g.update(
        Msg::Connection(connection::Msg::Link(link::Msg::Down("gone".into()))),
        now,
    );
    assert_eq!(starts(g.update(start(), now)), 0, "the agent is down");
}

// COMP-7, ADR 0008 (#316): the group tells the agent to forget the session of a job only when the
// jobs gave that job back: the end of a turn with no job held, and the end of an old session while
// another job runs, forget nothing.
#[test]
fn the_group_forgets_the_session_only_of_a_job_that_ended() {
    let mut g = running();
    let end = |key: &str| {
        Msg::from(agent::Event::TurnEnd {
            key: key.into(),
            stop: "end".into(),
        })
    };
    let none = g.update(end("(recap) a.md"), times::now());
    assert!(none.is_empty(), "no job held: {none:?}");
    let review = RecapJob {
        review: true,
        rel: "a.md".into(),
        ..Default::default()
    };
    let start = |key: &str, job| {
        Msg::Work(work::Msg::Jobs(jobs::Msg::Start {
            key: key.into(),
            job: Box::new(job),
        }))
    };
    g.update(start("(recap) review a.md", review), times::now());
    let job = RecapJob {
        rel: "a.md".into(),
        ..Default::default()
    };
    g.update(start("(recap) a.md", job), times::now());
    let old = g.update(end("(recap) review a.md"), times::now());
    assert!(old.is_empty(), "an old session: {old:?}");
    let out = g.update(end("(recap) a.md"), times::now());
    assert!(
        matches!(&agent_commands(out)[..], [agent::Cmd::Forget { key }] if key == "(recap) a.md")
    );
}

// COMP-1, COMP-4, ENV-1: the group builds its terminals from the plain data of its start: the
// first shell starts with the shell, the home and the variables that the start gave.
#[test]
fn the_group_builds_its_terminals_from_the_plain_data_of_its_start() {
    let start = Start {
        name_model: None,
        naming_off: false,
        root: PathBuf::from("/repo"),
        at: testing::now(),
        env: BTreeMap::new(),
        shell_env: BTreeMap::from([("HOME_ENV".to_string(), "kept".to_string())]),
        programs: Programs {
            handoff: None,
            shell: Some("/bin/fish".into()),
            home: Some("/home/x".into()),
        },
    };
    let mut g = Agent::of(start);
    let out = g.update(
        Msg::term_open_shell(0, PathBuf::from("/repo")),
        times::now(),
    );
    let [
        Out::TermsAsk(Cmd::Term(TermCmd::OpenShell {
            shell, env, home, ..
        })),
    ] = &out[..]
    else {
        panic!("{out:?}");
    };
    assert_eq!(shell.as_deref(), Some("/bin/fish"));
    assert_eq!(env.get("HOME_ENV").map(String::as_str), Some("kept"));
    assert_eq!(home.as_deref(), Some(Path::new("/home/x")));
}

// COMP-3, SESSIONS-6, SESSIONS-19: the quit that the terminals decide goes up to the root as an out
// of the group: the first quit asks, a quit within 5 s stops the sessions.
#[test]
fn the_decision_of_the_quit_goes_up_to_the_root() {
    let mut g = Agent::default();
    let at = times::now();
    let out = g.update(Msg::term_quit_again(), at);
    assert!(matches!(&out[..], [Out::QuitStops(false)]), "{out:?}");
    let out = g.update(Msg::term_quit_again(), at);
    assert!(
        matches!(
            &out[..],
            [
                Out::QuitStops(true),
                Out::TermsAsk(Cmd::Term(TermCmd::StopAll))
            ]
        ),
        "{out:?}"
    );
}

// COMP-3, COMP-4 (#310): the group lifts what the chat input and its edits tell into its own outs,
// each with the plain value that the root needs, and no out of the input is left for the root to
// name.
#[test]
fn the_group_lifts_the_outs_of_the_chat_input() {
    use crate::core::agent::conversation::chat_input::EditMsg;
    use crate::keys::ChatAct;
    let mut g = Agent::default();
    let typed = g.update(
        Msg::input(0, ComposerMsg::TypeStr("a".into())),
        times::now(),
    );
    assert!(typed.is_empty(), "{typed:?}");
    let pick = g.update(Msg::input(0, ComposerMsg::NextPick(0)), times::now());
    assert!(
        matches!(&pick[..], [Out::Chat(InputOut::Pick(_))]),
        "{pick:?}"
    );
    let paste = EditMsg::Act {
        act: ChatAct::Paste,
        width: 40,
        history: Vec::new(),
    };
    let pasted = g.update(Msg::edit(0, paste), times::now());
    assert!(
        matches!(&pasted[..], [Out::Chat(InputOut::Paste)]),
        "{pasted:?}"
    );
    let text = g.update(Msg::input(0, ComposerMsg::TakeText), times::now());
    assert!(
        matches!(&text[..], [Out::Chat(InputOut::Text(t))] if t == "a"),
        "{text:?}"
    );
}

// WORK-2, WORK-9, WORK-18, ADR 0008, COMP-4 (#316): the group tells the root, as facts, whether the
// agent can take a job, whether it is idle in the chat too, whether its job is the recap of a file,
// and when an automatic recap can start: only while the agent is idle.
#[test]
fn the_group_tells_when_the_agent_can_take_a_job() {
    let (mut g, now) = (running(), testing::now());
    assert!(!g.takes_job() && !g.idle(), "no name told yet");
    let ready = link::Msg::Ready {
        name: "claude".into(),
        images: false,
        fork: false,
        instructions: true,
    };
    g.update(
        Msg::Connection(connection::Msg::Link(ready)),
        times::at(now),
    );
    assert!(g.takes_job() && g.idle() && !g.answers());
    support::busy(&mut g, &app::session_key(0), "q", times::at(now));
    assert!(
        g.takes_job() && !g.idle() && g.answers(),
        "the chat answers"
    );
    let end = Msg::thread_turn_end(app::session_key(0), "end_turn".into(), false);
    g.update(end, times::at(now));
    assert!(!g.answers());
    let job = RecapJob {
        rel: "a.md".into(),
        ..Default::default()
    };
    let start = jobs::Msg::Start {
        key: "(recap) a.md".into(),
        job: Box::new(job),
    };
    g.update(Msg::Work(work::Msg::Jobs(start)), times::at(now));
    assert!(!g.takes_job() && !g.idle(), "a job runs");
    assert!(g.writes_recap_of("a.md") && !g.writes_recap_of("b.md"));
    assert_eq!(g.recap_at(now), None, "the agent is not idle");
    g.update(Msg::Work(work::Msg::Jobs(jobs::Msg::Drop)), times::at(now));
    assert_eq!(g.recap_at(now), Some(now));
    g.update(
        Msg::Work(work::Msg::Jobs(jobs::Msg::Recaps(recaps::Msg::AutoOff))),
        times::at(now),
    );
    assert_eq!(g.recap_at(now), None, "the automatic recaps are off");
}

// FILES-29, ADR 0008, COMP-4 (#316): the group tells the root whether the agent can take the recap
// of a worktree: it told its name and has no job in the background. It need not be idle, and the
// name that it told stays after the agent went down.
#[test]
fn the_group_tells_whether_the_agent_takes_the_recap_of_a_worktree() {
    let (mut g, now) = (running(), testing::now());
    assert!(!g.takes_worktree_recap(), "no name told yet");
    let ready = link::Msg::Ready {
        name: "claude".into(),
        images: false,
        fork: false,
        instructions: true,
    };
    g.update(
        Msg::Connection(connection::Msg::Link(ready)),
        times::at(now),
    );
    support::busy(&mut g, &app::session_key(0), "q", times::at(now));
    assert!(g.takes_worktree_recap(), "the chat answers: no matter");
    let job = RecapJob {
        rel: "a.md".into(),
        ..Default::default()
    };
    let start = jobs::Msg::Start {
        key: "(recap) a.md".into(),
        job: Box::new(job),
    };
    g.update(Msg::Work(work::Msg::Jobs(start)), times::at(now));
    assert!(!g.takes_worktree_recap(), "a job runs");
    g.update(Msg::Work(work::Msg::Jobs(jobs::Msg::Drop)), times::at(now));
    assert!(g.takes_worktree_recap());
    g.update(
        Msg::Connection(connection::Msg::Link(link::Msg::Down("gone".into()))),
        times::at(now),
    );
    assert!(
        g.takes_worktree_recap() && !g.takes_job(),
        "the told name stays after the agent went down"
    );
}

// ADR 0008, COMP-4, CLAUDE-37, ASIDE-6, ZENDO-2 (#314): the group tells the root, as facts, what the
// link knows of the agent process: it runs and starts until it tells its name, from when zendo asked
// for it; then its name, whether it takes images and whether it copies a session. When it goes
// down, the reason and the told name stay.
#[test]
fn the_group_tells_the_facts_of_the_agent_process() {
    let (mut g, now) = (Agent::default(), testing::now());
    assert!(!g.agent_running() && !g.agent_ready() && !g.agent_starts());
    assert_eq!((g.agent_name(), g.agent_down()), (None, None));
    assert!(!g.takes_images() && !g.cannot_fork() && g.agent_waits_since().is_none());
    let start = link::Msg::Start {
        command: "agent".into(),
        env: Default::default(),
        root: "/r".into(),
        log: "/r/log".into(),
    };
    g.update(
        Msg::Connection(connection::Msg::Link(start)),
        times::at(now),
    );
    assert!(g.agent_running() && g.agent_starts() && !g.agent_ready());
    assert_eq!(g.agent_waits_since(), Some(now));
    let ready = link::Msg::Ready {
        name: "claude".into(),
        images: true,
        fork: false,
        instructions: true,
    };
    g.update(
        Msg::Connection(connection::Msg::Link(ready)),
        times::at(now),
    );
    assert!(g.agent_ready() && !g.agent_starts() && g.agent_waits_since().is_none());
    assert!(g.takes_images() && g.cannot_fork());
    assert_eq!(g.agent_name().as_deref(), Some("claude"));
    g.update(
        Msg::Connection(connection::Msg::Link(link::Msg::Down("gone".into()))),
        times::at(now),
    );
    assert!(!g.agent_running() && g.agent_ready(), "the told name stays");
    assert_eq!(g.agent_down().as_deref(), Some("gone"));
    assert_eq!(g.agent_name().as_deref(), Some("claude"));
}

// NAMES-15, NAMES-21, PROFILE-14, FLOAT-19, WRITE-20, COMP-4 (#314): the group tells the root, as
// facts, whether the light model answers, whether zendo checks its login, whether the naming is off,
// and whether a question for a title waits for its answer; the model itself goes up as an out.
#[test]
fn the_group_tells_the_facts_of_the_light_model() {
    let (mut g, now) = (Agent::default(), testing::now());
    assert!(!g.light_ready() && !g.light_pending());
    assert!(!g.naming_off() && !g.asks_light_model());
    let found = AgentNews::found(Some(api()), None);
    g.update(Msg::from(found), times::at(now));
    assert!(g.light_pending() && !g.light_ready());
    let checked = g.update(Msg::from(AgentNews::checked(Some(api()))), times::at(now));
    assert!(g.light_ready() && !g.light_pending());
    assert!(
        matches!(&checked[..], [Out::Light { api: Some(a), checking: false }] if *a == api()),
        "the root hears the light model: {checked:?}"
    );
    let opened = testing::clock().1;
    let question = link::Question::Title { opened, old: None };
    let ask = link::Msg::AskApi {
        question: question.clone(),
        prompt: "title".into(),
        image: None,
    };
    g.update(Msg::Connection(connection::Msg::Link(ask)), times::at(now));
    assert!(g.asks_light_model() && g.asks_title(opened));
    let answer = AgentNews::answer(question, Ok("A title".into()));
    g.update(Msg::from(answer), times::at(now));
    assert!(!g.asks_light_model() && !g.asks_title(opened));
    let off = Start {
        name_model: None,
        naming_off: true,
        root: PathBuf::from("/repo"),
        at: now,
        env: BTreeMap::new(),
        shell_env: BTreeMap::new(),
        programs: Programs::default(),
    };
    assert!(Agent::of(off).naming_off());
}

/// The group of an agent that told whether it copies a session.
fn forks_told(fork: bool) -> Agent {
    let mut g = running();
    let ready = link::Msg::Ready {
        name: "claude".into(),
        images: true,
        fork,
        instructions: true,
    };
    g.update(Msg::Connection(connection::Msg::Link(ready)), times::now());
    g
}

// ASIDE-6, COMP-3 (#314): the group refuses a side chat of an agent that copies no session: it
// opens none and tells the root, which says why in the chat; another agent opens it.
#[test]
fn the_group_refuses_a_side_chat_of_an_agent_that_copies_no_session() {
    let open = || Msg::side_open(0);
    let mut g = forks_told(false);
    let outs = g.update(open(), times::now());
    assert!(
        matches!(&outs[..], [Out::SideRefused(why)] if why.contains("no side chats")),
        "{outs:?}"
    );
    assert!(g.side_tabs(0).is_empty());
    let mut g = forks_told(true);
    let outs = g.update(open(), times::now());
    assert!(
        outs.iter().any(|o| matches!(o, Out::SideOpened { .. })),
        "{outs:?}"
    );
}

/// The ask for the number of a fork of agent session `s`, and why the group refuses it, if it does.
fn fork_refused(g: &mut Agent, s: usize) -> Option<&'static str> {
    let outs = g.update(Msg::side_ask_number(s, 0, 1), times::now());
    match outs.as_slice() {
        [Out::SideRefused(why)] => Some(why),
        [Out::Ask(Cmd::Forks(_))] => None,
        _ => panic!("a refusal or the ask of the number: {outs:?}"),
    }
}

// FORK-9, ASIDE-22, COMP-3 (#314): the group asks no number for a fork that cannot open, and tells
// the root why: the tab of the session that shows is a fork, its thread runs in its terminal, the
// agent copies no session, or the session has 5 forks; else the ask goes to the runtime.
#[test]
fn the_group_refuses_a_fork_that_cannot_open() {
    use crate::core::shared::session::{Fact, News, SLOTS, State};
    use crate::text::session_ids as ids;
    assert_eq!(fork_refused(&mut forks_told(true), 0), None);
    let why = fork_refused(&mut forks_told(false), 0);
    assert!(
        why.is_some_and(|why| why.contains("cannot copy a session")),
        "{why:?}"
    );
    let mut g = forks_told(true);
    (0..agent::MOST_TABS).for_each(|n| {
        g.update(Msg::side_open_fork(0, ids::fork(0, n), false), times::now());
    });
    let why = fork_refused(&mut g, 0);
    assert!(why.is_some_and(|why| why.contains("5 forks")), "{why:?}");
    assert_eq!(
        fork_refused(&mut g, 1),
        None,
        "the forks of another session"
    );
    g.update(Msg::side_open_fork(1, ids::fork(1, 0), true), times::now());
    let why = fork_refused(&mut g, 1);
    assert!(
        why.is_some_and(|why| why.contains("no forks of its own")),
        "{why:?}"
    );
    let mut facts = vec![None; SLOTS];
    facts[2] = Some(Fact {
        state: State::Works,
        pid: Some(7),
        busy: true,
        pending: None,
        result: None,
    });
    let news = News {
        facts,
        ..News::default()
    };
    g.update(Msg::from(TermNews::Terms(Box::new(news))), times::now());
    let why = fork_refused(&mut g, 2);
    assert!(
        why.is_some_and(|why| why.contains("runs in its terminal")),
        "{why:?}"
    );
}

// CLAUDE-37, COMP-7 (#314): a question for the name of an image that no light model takes stays in
// the group: the image gets no name, and the root hears nothing.
#[test]
fn an_image_that_no_light_model_takes_stays_in_the_group() {
    let mut g = Agent::default();
    let ask = link::Msg::AskApi {
        question: link::Question::Image("/tmp/a.png".into()),
        prompt: images::IMAGE_PROMPT.into(),
        image: Some("/tmp/a.png".into()),
    };
    let out = g.update(Msg::Connection(connection::Msg::Link(ask)), times::now());
    assert!(out.is_empty(), "{out:?}");
}

/// A message of the board from session 1, for the outs of the board.
fn board_msg(text: &str) -> board::Msg {
    board::Msg {
        id: "m1".into(),
        repo: "zendo".into(),
        from: 1,
        to: None,
        kind: board::Kind::Task,
        status: None,
        in_reply_to: None,
        reply_to: None,
        text: text.into(),
    }
}

// COMP-2, COMP-3, BOARD-2, BOARD-10, BOARD-21, BOARD-37: what the board tells goes to the root as an
// out of the group, which names no out of the board; the reply to a question of the board stays in
// the group. A unit test of the lift; the group gives its outs through `update` in
// `the_board_answers_through_the_group` and `the_answer_to_a_task_of_the_board_gives_only_its_command`.
#[test]
fn the_outs_of_the_board_become_outs_of_the_group() {
    use super::lift::board_said;
    use crate::core::shared::board::BoardOut as B;
    let won = board_said(B::Won {
        session: 2,
        msgs: vec![board_msg("hi")],
    });
    assert!(matches!(won, Some(Out::BoardWon { session: 2, msgs }) if msgs.len() == 1));
    assert!(matches!(board_said(B::Held(3)), Some(Out::BoardHeld(3))));
    let watched = board_said(B::Watched {
        session: 1,
        msg: board_msg("w"),
    });
    assert!(matches!(watched, Some(Out::BoardWatched { session: 1, msg }) if msg.text == "w"));
    let ask = board_said(B::Ask {
        request: 9,
        msg: board_msg("t"),
    });
    assert!(matches!(ask, Some(Out::BoardAsk { request: 9, msg }) if msg.text == "t"));
    let context = board_said(B::Context("posts".into()));
    assert!(matches!(context, Some(Out::BoardContext(text)) if text == "posts"));
    assert!(board_said(B::Replied).is_none());
}

// COMP-3, COMP-4, COMP-6, BOARD-17, BOARD-22: the posts of a session and the command of the quit come
// from the group as its outs: the command as a command of the group, in the order of the outs.
#[test]
fn the_board_answers_through_the_group() {
    use crate::core::shared::board::{BoardAsk, Cmd as BoardCmd};
    let mut g = Agent::default();
    let context = g.update(Msg::board_context(0, 0), times::now());
    assert!(
        matches!(&context[..], [Out::BoardContext(_)]),
        "{context:?}"
    );
    g.update(
        Msg::board_open(PathBuf::from("/b"), "zendo".into()),
        times::now(),
    );
    let quit = g.update(Msg::board_quit(), times::now());
    assert!(
        matches!(
            &quit[..],
            [Out::BoardCmd(Cmd::Board(BoardCmd { ask: BoardAsk::Unbeat, dir, .. }))] if dir == Path::new("/b")
        ),
        "{quit:?}"
    );
}

// COMP-3, COMP-4, COMP-7, BOARD-10: the answer to a task of the board that no session took goes to
// the board, whose command of the journal is the only out of the group: the reply that the board
// tells stays in the group, and no answer goes to the agent.
#[test]
fn the_answer_to_a_task_of_the_board_gives_only_its_command() {
    use crate::core::shared::board::BoardAsk;
    let mut g = running();
    g.update(
        Msg::board_open(PathBuf::from("/b"), "zendo".into()),
        times::now(),
    );
    let line = board::Line {
        at: 1,
        ev: board::Event::Msg(board_msg("a task")),
    };
    g.update(Msg::from(BoardNews::Events(vec![line])), times::now());
    let tick = g.update(Msg::Settle(super::Settle::default()), times::now());
    let request = tick.iter().find_map(|o| match o {
        Out::BoardAsk { request, .. } => Some(*request),
        _ => None,
    });
    let request = request.unwrap_or_else(|| panic!("the board asks which session: {tick:?}"));
    asked(&mut g, request);
    let outs = g.update(
        support::to_thread(transcript::Msg::Choose {
            key: app::session_key(0),
            choice: transcript::Choice::Answer(String::new()),
        }),
        times::now(),
    );
    assert!(
        matches!(
            &outs[..],
            [Out::BoardCmd(Cmd::Board(board::Cmd {
                ask: BoardAsk::Append(_),
                ..
            }))]
        ),
        "{outs:?}"
    );
}

// NOTE-22, NOTE-23, seam 3 (step S6): the group tells whether a markdown text lacks a title, or
// front matter but in a note, so the root asks for the metadata with a fact of the group and
// names no rule of the metadata.
#[test]
fn the_group_tells_whether_a_text_lacks_a_title_or_front_matter() {
    let lacks = Agent::lacks_meta;
    assert!(lacks("Text\n", false) && lacks("# T\n", false));
    assert!(!lacks("# N\n", true), "a note gets no front matter");
    assert!(!lacks("---\nx: y\n---\n# Full\n", false));
    assert!(!lacks("  \n", false), "a blank text");
}

// HANDOFF-1, HANDOFF-4, VIEW-9: after a stop, the group tells the time from which a second `ctrl-o`
// holds again, 5 s after the stop, so the screen wakes then; with no stop it tells none.
#[test]
fn the_group_tells_when_a_second_hold_comes_after_a_stop() {
    let mut g = Agent::default();
    let t = times::now().instant;
    assert_eq!(g.hold_again_at(), None, "no hold");
    g.update(Msg::hold_start(0, t), times::now());
    assert_eq!(g.hold_again_at(), None, "a hold with no stop");
    let stop = t + Duration::from_secs(1);
    g.update(Msg::hold_again(stop), times::now());
    assert_eq!(g.hold_again_at(), Some(stop + Duration::from_secs(5)));
}

/// The facts that choose a receiver, which the outs of one update tell.
fn told(outs: &[Out]) -> Vec<AgentShown> {
    let shown = |o: &Out| match o {
        Out::Shown(shown) => Some(*shown),
        _ => None,
    };
    outs.iter().filter_map(shown).collect()
}

// D-R1-2: the group tells its panes once after an update that changed them, and nothing after an
// update that did not; a new group starts as the copy of the root starts.
#[test]
fn the_group_tells_its_panes_once_per_change() {
    let (mut g, at) = (Agent::default(), times::now());
    assert_eq!(g.shown(), AgentShown::default());
    let shown = AgentShown {
        chat: true,
        ..AgentShown::default()
    };
    assert_eq!(told(&g.update(Msg::view_show(), at)), [shown]);
    assert_eq!(told(&g.update(Msg::view_show(), at)), [], "no change");
    assert_eq!(
        told(&g.update(Msg::view_hide(), at)),
        [AgentShown::default()]
    );
}
