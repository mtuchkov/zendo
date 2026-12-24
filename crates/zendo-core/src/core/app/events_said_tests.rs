//! The groups of the out-messages of the agent group in the root: each helper takes only the outs
//! of its group.
use super::{answers_said, forks_said, terms_said, threads_said};
use crate::core::agent::Out as AgentOut;
use crate::core::app::Commands;
use crate::core::app::new::tests;

// COMP-3: `agent_said` gives `threads_said` only the outs of its group; another out there is a defect
// of the routing, not an out to drop. A `debug_assert!` holds only in a debug build.
#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "`agent_said` gave `threads_said` another out")]
fn an_out_of_another_group_in_threads_said_is_a_defect() {
    let (mut app, mut cmds) = (tests::app(), Commands::default());
    threads_said(&mut app, &mut cmds, AgentOut::Reload);
}

// COMP-3: `agent_said` gives `terms_said` only the outs of its group; another out there is a defect
// of the routing, not an out to drop. A `debug_assert!` holds only in a debug build.
#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "`agent_said` gave `terms_said` another out")]
fn an_out_of_another_group_in_terms_said_is_a_defect() {
    let (mut app, mut cmds) = (tests::app(), Commands::default());
    terms_said(&mut app, &mut cmds, AgentOut::Reload);
}

// COMP-3: `agent_said` gives `forks_said` only the outs of its group; another out there is a defect
// of the routing, not an out to drop. A `debug_assert!` holds only in a debug build.
#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "`agent_said` gave `forks_said` another out")]
fn an_out_of_another_group_in_forks_said_is_a_defect() {
    let (mut app, mut cmds) = (tests::app(), Commands::default());
    forks_said(&mut app, &mut cmds, AgentOut::Reload);
}

// COMP-3: `agent_said` gives `answers_said` only the outs of its group; another out there is a
// defect of the routing, not an out to drop. A `debug_assert!` holds only in a debug build.
#[cfg(debug_assertions)]
#[test]
#[should_panic(expected = "`agent_said` gave `answers_said` another out")]
fn an_out_of_another_group_in_answers_said_is_a_defect() {
    let (mut app, mut cmds) = (tests::app(), Commands::default());
    answers_said(&mut app, &mut cmds, AgentOut::Reload);
}
