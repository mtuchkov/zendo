use super::*;
use crate::core::side_chats::{Cmd as ForkCmd, Msg as SidesMsg, Told};

/// The ticket of the question for the number of a fork of agent session 0 among `cmds`.
fn number_asked(cmds: &[Cmd]) -> Option<u64> {
    cmds.iter().find_map(|c| match c {
        Cmd::AgentGroup(crate::core::agent::Cmd::Forks(ForkCmd::Number {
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
    Msg::AgentGroup(AgentMsg::Sides(SidesMsg::Told(Told::Number {
        n: Some(n),
        ticket,
    })))
}

// FORK-6, FORK-7, COMP-6, TICKET-1: `/fork` asks the runtime for the number of the fork through the
// agent group; an answer whose ticket does not wait opens no fork, and the answer of the question
// that waits opens it once.
#[test]
fn a_fork_opens_only_at_the_answer_that_waits() {
    let mut app = crate::core::app::new::tests::app();
    let q = Question {
        shown: "/fork go on".into(),
        text: "/fork go on".into(),
        ..Question::default()
    };
    let (_, cmds) =
        crate::core::app::step::run(&mut app, |app, cmds| open_tab(app, cmds, q, ALL_KEY.into()));
    let ticket = number_asked(&cmds).unwrap_or_else(|| {
        panic!("the number of the fork is asked through the agent group: {cmds:?}")
    });
    let at = crate::testing::now();
    crate::core::app::step::update(&mut app, number_told(3, ticket + 1), at);
    assert!(
        app.agent.sides().of(0).is_empty(),
        "an answer that no fork waits for opens none"
    );
    crate::core::app::step::update(&mut app, number_told(3, ticket), at);
    let forks: Vec<String> = app
        .agent
        .sides()
        .of(0)
        .iter()
        .map(|x| x.key().to_string())
        .collect();
    assert_eq!(
        forks,
        [crate::core::side_chats::fork_key(ids::fork(0, 3))],
        "the fork that waited opens with its number"
    );
    crate::core::app::step::update(&mut app, number_told(4, ticket), at);
    assert_eq!(app.agent.sides().of(0).len(), 1, "the answer goes on once");
}
