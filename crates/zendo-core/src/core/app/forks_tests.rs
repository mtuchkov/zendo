use super::{App, Question, Then, close_fork, ids, io, open_tab, session_key, sides_msg};
use crate::core::agent;
use crate::core::agent::{ForkCmd, SidesMsg, Told};
use crate::core::app::cmd::Cmd;
use crate::core::app::msg::Msg;
use crate::core::app::new::tests;
use crate::core::app::{ALL_KEY, ComposerMsg, chat, events, step};
use crate::core::shared::agent::{self as agent_types, Event, fork_key};
use crate::core::times;

/// The ticket of the question for the number of a fork of agent session 0 among `cmds`.
fn number_asked(cmds: &[Cmd]) -> Option<u64> {
    cmds.iter().find_map(|c| match c {
        Cmd::Agent(agent::Cmd::Forks(ForkCmd::Number {
            parent: 0,
            start: 0,
            ticket,
        })) => Some(*ticket),
        _ => None,
    })
}

/// The answer of the runtime with the number `n` for the question `ticket`, as the runtime gives
/// it: in the messages of the agent group and of the side chats (COMP-6).
fn number_told(n: usize, ticket: u64) -> Msg {
    Msg::agent(Told::Number { n: Some(n), ticket })
}

// FORK-6, FORK-7, COMP-6, TICKET-1: `/fork` asks the runtime for the number of the fork through the
// agent group; an answer whose ticket does not wait opens no fork, and the answer of the question
// that waits opens it once.
#[test]
fn a_fork_opens_only_at_the_answer_that_waits() {
    let mut app = tests::app();
    let q = Question {
        shown: "/fork go on".into(),
        text: "/fork go on".into(),
        ..Question::default()
    };
    let (_, cmds) = step::run(&mut app, |app, cmds| open_tab(app, cmds, q, ALL_KEY.into()));
    let ticket = number_asked(&cmds).unwrap_or_else(|| {
        panic!("the number of the fork is asked through the agent group: {cmds:?}")
    });
    let at = times::now();
    step::update(&mut app, number_told(3, ticket + 1), at);
    assert!(
        app.agent.sides().of(0).is_empty(),
        "an answer that no fork waits for opens none"
    );
    step::update(&mut app, number_told(3, ticket), at);
    let forks: Vec<String> = app
        .agent
        .sides()
        .of(0)
        .iter()
        .map(|x| x.key().to_string())
        .collect();
    assert_eq!(
        forks,
        [fork_key(ids::fork(0, 3))],
        "the fork that waited opens with its number"
    );
    step::update(&mut app, number_told(4, ticket), at);
    assert_eq!(app.agent.sides().of(0).len(), 1, "the answer goes on once");
}

/// The fork `0-1` of agent session 0 as a tab that shows; its key.
fn fork_tab(app: &mut App) -> String {
    let id = ids::fork(0, 1);
    step::run(app, |app, cmds| {
        sides_msg(
            app,
            cmds,
            SidesMsg::OpenFork {
                session: 0,
                id,
                show: true,
            },
        )
    });
    fork_key(id)
}

/// The ticket of the look at the checkouts among `cmds`.
fn dirty_asked(cmds: &[Cmd]) -> Option<u64> {
    cmds.iter().find_map(|c| match c {
        Cmd::Agent(agent::Cmd::Forks(ForkCmd::Dirty { ticket, .. })) => Some(*ticket),
        _ => None,
    })
}

/// The answer `told` of the runtime about the checkouts, as the runtime gives it (COMP-6).
fn told(app: &mut App, told: Told) {
    step::update(app, Msg::agent(told), times::now());
}

// FORK-8, FORK-19, TICKET-1: the close of a fork waits for the look at its checkout; an answer of
// another ticket, a failed look, and a late answer after the action went on close no fork.
#[test]
fn a_fork_closes_only_at_the_look_that_waits() {
    let mut app = tests::app();
    let key = fork_tab(&mut app);
    let open = |app: &App| app.agent.sides().of(0).len();
    let (_, cmds) = step::run(&mut app, |app, cmds| close_fork(app, cmds, &key));
    let ticket = dirty_asked(&cmds)
        .unwrap_or_else(|| panic!("the close looks at the checkout first: {cmds:?}"));
    told(
        &mut app,
        Told::Dirty {
            dirty: None,
            ticket: ticket + 1,
        },
    );
    assert_eq!(
        open(&app),
        1,
        "an answer that no close waits for closes nothing"
    );
    told(
        &mut app,
        Told::Dirty {
            dirty: None,
            ticket,
        },
    );
    assert_eq!(open(&app), 0, "the close that waited goes on");
    fork_tab(&mut app);
    told(
        &mut app,
        Told::Dirty {
            dirty: None,
            ticket,
        },
    );
    assert_eq!(
        open(&app),
        1,
        "a second answer to the same look closes nothing"
    );
    let (_, cmds) = step::run(&mut app, |app, cmds| close_fork(app, cmds, &key));
    let ticket = dirty_asked(&cmds).expect("the second close looks at the checkout");
    told(&mut app, Told::Failed { ticket });
    told(
        &mut app,
        Told::Dirty {
            dirty: None,
            ticket,
        },
    );
    assert_eq!(open(&app), 1, "a failed look ends the wait of its close");
}

/// The text of the chat input of agent session 0.
fn typed(app: &App) -> String {
    app.agent.input_text(0)
}

// FAIL-1, FORK-6, HISTORY-12: a question about the checkouts that fails gives the text that the
// user typed back to the input of its thread: `/fork …` that waited for its number, and `/new …`
// that waited for the look at the checkout.
#[test]
fn a_failed_question_gives_the_typed_text_back() {
    let mut app = tests::app();
    let q = Question {
        shown: "/fork go on".into(),
        text: "/fork go on".into(),
        ..Question::default()
    };
    let (_, cmds) = step::run(&mut app, |app, cmds| open_tab(app, cmds, q, ALL_KEY.into()));
    let ticket = number_asked(&cmds).expect("the number of the fork is asked");
    told(&mut app, Told::Failed { ticket });
    assert_eq!(
        typed(&app),
        "/fork go on",
        "the fork goes back into the input"
    );
    let (_, _) = step::run(&mut app, |app, cmds| {
        chat::input(app, cmds, ComposerMsg::TakeText)
    });
    let q = Question {
        shown: "/new x".into(),
        text: "/new x".into(),
        ..Question::default()
    };
    let then = Then::Ask {
        session: 0,
        key: session_key(0),
        q,
        scope: ALL_KEY.into(),
    };
    let (_, cmds) = step::run(&mut app, |app, cmds| io::confirm_dirty(app, cmds, then));
    let ticket = dirty_asked(&cmds)
        .unwrap_or_else(|| panic!("the new thread looks at the checkout: {cmds:?}"));
    told(&mut app, Told::Failed { ticket });
    assert_eq!(
        typed(&app),
        "/new x",
        "the new thread goes back into the input"
    );
}

// FORK-10, ACT-4: the question of an edit of a fork outside its worktree is a question of the turn
// of the fork: the end of the turn closes it, and no later pick goes to the agent.
#[test]
fn the_end_of_its_turn_closes_the_outside_question_of_a_fork() {
    let mut app = tests::app();
    let key = fork_tab(&mut app);
    let choice = agent_types::Choice {
        id: "allow".into(),
        name: "Allow".into(),
        allow: true,
        always: false,
    };
    let edit = Event::Permission {
        key: key.clone(),
        request: 1,
        title: "Edit /elsewhere/a.md".into(),
        kind: "edit".into(),
        diffs: Vec::new(),
        choices: vec![choice],
    };
    let (_, cmds) = step::run(&mut app, |app, cmds| {
        events::agent_msg(app, cmds, agent::Msg::Event(edit))
    });
    let edit = cmds.into_iter().find_map(|c| match c {
        Cmd::Agent(agent::Cmd::Forks(ForkCmd::Edit(edit))) => Some(edit),
        _ => None,
    });
    let edit = edit.expect("the edit of the fork asks whether it stays in its worktree");
    told(
        &mut app,
        Told::Edit {
            edit,
            outside: true,
        },
    );
    let asking = |app: &App| {
        app.agent
            .threads()
            .get(&key)
            .is_some_and(|t| t.asking().is_some())
    };
    assert!(asking(&app), "the question waits");
    let ended = agent::Msg::Event(Event::TurnEnd {
        key: key.clone(),
        stop: "cancelled".into(),
    });
    step::update(&mut app, Msg::agent(ended), times::now());
    assert!(!asking(&app), "the end of the turn closes it");
}
