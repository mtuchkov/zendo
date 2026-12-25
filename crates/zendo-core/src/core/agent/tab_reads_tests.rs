use super::super::{Agent, Msg};
use crate::core::agent::connection::{self, link};
use crate::core::agent::side_chats;
use crate::core::shared::agent::Tab;
use crate::core::times;
use crate::text::session_ids as ids;

/// A group whose agent runs and copies a session, so that it opens side chats and forks.
fn forking() -> Agent {
    let mut g = Agent::default();
    let start = link::Msg::Start {
        command: "agent".into(),
        env: Default::default(),
        root: "/r".into(),
        log: "/r/log".into(),
    };
    g.update(Msg::Connection(connection::Msg::Link(start)), times::now());
    let ready = link::Msg::Ready {
        name: "claude".into(),
        images: true,
        fork: true,
    };
    g.update(Msg::Connection(connection::Msg::Link(ready)), times::now());
    g
}

// ASIDE-9, ASIDE-11, ASIDE-12, FORK-1, COMP-11: the group tells the tabs of the second row as plain
// facts: the tabs of an agent session with their keys, labels, inputs and forks, the tab that
// shows, the session of a tab, and the zendo sessions of the tabs of forks.
#[test]
fn the_group_tells_the_tabs_of_a_session_as_facts() {
    let mut g = forking();
    assert!(g.side_tabs(0).is_empty());
    g.update(
        Msg::Sides(side_chats::Msg::Open { session: 0 }),
        times::now(),
    );
    let fork = ids::fork(0, 1);
    let open = side_chats::Msg::OpenFork {
        session: 0,
        id: fork,
        show: false,
    };
    g.update(Msg::Sides(open), times::now());
    let tabs = g.side_tabs(0);
    assert_eq!(tabs.len(), 2, "{tabs:?}");
    let (side, forked) = (&tabs[0], &tabs[1]);
    assert_eq!((side.fork, forked.fork), (None, Some(fork)));
    assert!(side.label.starts_with("side 1"), "{side:?}");
    assert_ne!(side.input, forked.input);
    assert_eq!(g.side_tab(&side.key), Some(side.clone()));
    assert_eq!(g.side_tab("no such tab"), None::<Tab>);
    assert_eq!(g.side_session(&forked.key), Some(0));
    assert_eq!(g.side_session("no such tab"), None);
    assert_eq!(
        g.side_shown(0),
        Some(side.key.clone()),
        "a new side chat shows"
    );
    assert_eq!(g.side_shown(1), None);
    assert_eq!(g.fork_tabs(), vec![fork]);
    assert!(g.side_tabs(1).is_empty());
}

// COMP-2, COMP-5, ASIDE-4, ASIDE-11, FORK-1: the root tells the side chats through the
// constructors of the group, and names no message of the side chats.
#[test]
fn the_root_tells_the_side_chats_through_the_constructors_of_the_group() {
    let mut g = forking();
    let at = times::now();
    g.update(Msg::side_open(0), at);
    let fork = ids::fork(0, 1);
    g.update(Msg::side_open_fork(0, fork, true), at);
    let tabs = g.side_tabs(0);
    assert_eq!(tabs.len(), 2, "{tabs:?}");
    assert_eq!(g.side_shown(0), Some(tabs[1].key.clone()), "the fork shows");
    g.update(Msg::side_step(0, true), at);
    assert_eq!(g.side_shown(0), Some(tabs[0].key.clone()));
    g.update(Msg::side_show(0, None), at);
    assert_eq!(g.side_shown(0), None, "the thread shows");
    g.update(Msg::side_close(tabs[0].key.clone()), at);
    assert_eq!(g.side_tabs(0), vec![tabs[1].clone()]);
}
