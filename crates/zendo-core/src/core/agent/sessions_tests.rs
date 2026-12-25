//! The sessions group alone (COMP-4): a model and a message, and its outs, with no other group.
use super::{Msg, Out, Sessions};
use crate::core::shared::agent::FORK_ASK;
use crate::core::shared::agent::{NamesOut, Pick, SideOut};
use crate::core::shared::items::Told;
use crate::core::times;

/// The sessions after the message `msg`, where the agent copies a session unless `cannot_fork`,
/// and the names wait while `names_wait`.
fn step(s: &mut Sessions, msg: Msg, (cannot_fork, names_wait): (bool, bool)) -> Vec<Out> {
    s.update(msg, times::now().instant, (cannot_fork, names_wait))
}

/// The answer `value` of the user to the question `request`.
fn reply(request: u64, value: &str) -> Msg {
    let pick = Pick {
        values: vec![value.to_string()],
        ..Pick::default()
    };
    Msg::Reply {
        request,
        picks: Some(vec![pick]),
    }
}

// FORK-10, BOARD-10, ASK-1, COMP-7: the answer of the user to an edit of a fork outside its
// worktree goes to the permission of the agent with the request of the agent; an answer that no
// fork and no board asked goes on for the agent.
#[test]
fn the_sessions_route_the_answer_of_the_user() {
    let mut s = Sessions::default();
    let outs = step(&mut s, reply(FORK_ASK + 4, "once"), (false, false));
    assert!(
        matches!(&outs[..], [Out::Sides(SideOut::Allow { request: 4, option: Some(o) })] if o == "once"),
        "{outs:?}"
    );
    let outs = step(&mut s, reply(7, "yes"), (false, false));
    assert!(
        matches!(
            &outs[..],
            [Out::Unreplied {
                request: 7,
                picks: Some(_)
            }]
        ),
        "{outs:?}"
    );
}

// ASIDE-6, FORK-9, COMP-3: an agent that copies no session gets no side chat and no number for a
// fork; the sessions tell why, and open nothing.
#[test]
fn the_sessions_refuse_the_tabs_of_an_agent_that_copies_no_session() {
    let mut s = Sessions::default();
    let outs = step(&mut s, Msg::side_open(0), (true, false));
    assert!(
        matches!(&outs[..], [Out::Refused(why)] if why.contains("no side chats")),
        "{outs:?}"
    );
    assert!(s.side_tabs(0).is_empty());
    let outs = step(&mut s, Msg::side_ask_number(0, 0, 1), (true, false));
    assert!(
        matches!(&outs[..], [Out::Refused(why)] if why.contains("cannot copy a session")),
        "{outs:?}"
    );
    let outs = step(&mut s, Msg::side_open(0), (false, false));
    assert!(
        matches!(&outs[..], [Out::Sides(SideOut::Opened { .. })]),
        "{outs:?}"
    );
}

// PROFILE-14, NAMES-21, NAMES-1: while the names wait, a due check asks no name; else the question
// goes up, and the sessions know when they asked.
#[test]
fn the_names_ask_only_while_they_do_not_wait() {
    let check = || {
        let told = Told {
            asked: true,
            complete: true,
            size: 100,
        };
        Msg::name_check(0, "c".into(), told, None, times::now().instant)
    };
    let mut s = Sessions::default();
    assert!(step(&mut s, check(), (false, true)).is_empty());
    assert_eq!(s.name_asked("c"), None);
    let outs = step(&mut s, check(), (false, false));
    assert!(
        matches!(&outs[..], [Out::Names(NamesOut::Ask { n: 0, id })] if id == "c"),
        "{outs:?}"
    );
    assert_eq!(s.name_asked("c"), Some(100));
}
