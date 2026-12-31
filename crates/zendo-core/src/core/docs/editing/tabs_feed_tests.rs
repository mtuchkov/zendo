//! How the editing group routes a message of the tabs to the tabs of each agent session, alone
//! (COMP-4).
use super::route;
use crate::core::docs::editing::tabs;
use crate::core::docs::editing::tabs::saved::Saved;
use crate::core::docs::editing::tabs::{Msg, News, Out, SessionMsg, Tabs};
use crate::core::shared;
use crate::core::shared::state::LastDoc;
use crate::core::shared::tab_row::{Facts, Files, Whose};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// The tabs of each agent session that has some, as the docs group holds them.
type Sessions = BTreeMap<usize, Tabs>;

fn open(sessions: &mut Sessions, session: usize, path: &str) -> Vec<(usize, Out)> {
    route(
        sessions,
        Msg::Of {
            session,
            msg: SessionMsg::Open {
                path: path.into(),
                unsaved: Default::default(),
            },
        },
    )
}

fn paths(sessions: &Sessions, session: usize) -> Option<Vec<String>> {
    sessions.get(&session).map(|t| t.view().paths)
}

fn saved(paths: &[&str]) -> Saved {
    let doc = |p: &&str| LastDoc {
        path: (*p).into(),
        ..Default::default()
    };
    Saved {
        docs: paths.iter().map(doc).collect(),
        ..Saved::default()
    }
}

// TABS-3: each agent session has tabs of its own; a message of one session gives the out of its
// tabs with the session, and the tabs of the other sessions stay.
#[test]
fn a_message_goes_to_the_tabs_of_its_session() {
    let mut sessions = Sessions::default();
    assert_eq!(open(&mut sessions, 1, "a.md"), vec![(1, Out::Changed)]);
    assert_eq!(open(&mut sessions, 2, "b.md"), vec![(2, Out::Changed)]);
    assert_eq!(open(&mut sessions, 1, "a.md"), vec![(1, Out::Same)]);
    assert_eq!(paths(&sessions, 1), Some(vec!["a.md".to_string()]));
    assert_eq!(paths(&sessions, 2), Some(vec!["b.md".to_string()]));
    assert_eq!(sessions.keys().copied().collect::<Vec<_>>(), vec![1, 2]);
}

// TABS-13: the tabs of the saved state replace the tabs of each session: a session that the state
// does not name has no tabs after it.
#[test]
fn the_saved_tabs_replace_the_tabs() {
    let mut sessions = Sessions::default();
    open(&mut sessions, 1, "a.md");
    let state = BTreeMap::from([(2, saved(&["b.md", "c.md"]))]);
    let loaded = Msg::Loaded {
        saved: state,
        last: BTreeMap::new(),
    };
    assert!(route(&mut sessions, loaded).is_empty());
    assert_eq!(
        paths(&sessions, 1),
        None,
        "the tabs of a session that the state does not name go"
    );
    assert_eq!(
        paths(&sessions, 2),
        Some(vec!["b.md".to_string(), "c.md".to_string()])
    );
}

// FILES-50 (ADR 0054): the last document that an older zendo kept apart is the first tab of a
// session with no tab; a session with tabs keeps them as they are.
#[test]
fn the_last_document_of_an_older_zendo_is_the_first_tab() {
    let mut sessions = Sessions::default();
    let doc = |path: &str| LastDoc {
        path: path.into(),
        ..Default::default()
    };
    let loaded = Msg::Loaded {
        saved: BTreeMap::from([(2, saved(&["b.md"]))]),
        last: BTreeMap::from([(1, doc("a.md")), (2, doc("c.md"))]),
    };
    route(&mut sessions, loaded);
    assert_eq!(paths(&sessions, 1), Some(vec!["a.md".to_string()]));
    assert_eq!(paths(&sessions, 2), Some(vec!["b.md".to_string()]));
}

// TABS-14: a rename in zendo changes the tabs of the sessions that it names, and no other tabs; a
// session with no tabs gets none.
#[test]
fn a_rename_changes_the_tabs_of_its_sessions() {
    let mut sessions = Sessions::default();
    open(&mut sessions, 1, "a.md");
    open(&mut sessions, 2, "a.md");
    let renamed = Msg::Renamed {
        old: "a.md".into(),
        new: "b.md".into(),
        sessions: vec![1, 3],
    };
    assert!(route(&mut sessions, renamed).is_empty());
    assert_eq!(paths(&sessions, 1), Some(vec!["b.md".to_string()]));
    assert_eq!(
        paths(&sessions, 2),
        Some(vec!["a.md".to_string()]),
        "a session that the rename does not name"
    );
    assert_eq!(paths(&sessions, 3), None, "a session with no tabs");
}

fn files(path: &str) -> Files {
    Files {
        checkout: PathBuf::from("/r"),
        tabs: vec![(path.into(), PathBuf::from("/r").join(path))],
        ..Files::default()
    }
}

/// The question that the tabs of `session` ask for `files`: its ticket, with the session.
fn ask(sessions: &mut Sessions, session: usize, files: &Files) -> (usize, shared::Ticket) {
    let follow = Msg::follow(session, files.clone());
    match route(sessions, follow).pop() {
        Some((
            asked,
            Out::Ask {
                ask: tabs::Cmd::Whose { ticket, .. },
                ..
            },
        )) => (asked, ticket),
        outs => panic!("no question: {outs:?}"),
    }
}

/// The answer to the question `ticket` of the tabs of `session` about `files`: outside.
fn found(session: usize, ticket: shared::Ticket, files: &Files) -> Msg {
    Msg::News(News::Whose {
        session,
        ticket,
        files: files.clone(),
        facts: vec![Facts::default()],
        rules: Vec::new(),
    })
}

/// Whose the file of the one tab of `files` is, as the tabs of session 1 know it.
fn known(sessions: &Sessions, files: &Files) -> Option<Whose> {
    let (path, file) = &files.tabs[0];
    sessions
        .get(&1)
        .and_then(|t| t.whose().view().of(&files.checkout, path, file))
}

// TABS-21, TABS-22: the question of the tabs of a session comes with the session; the answer
// whose files the tabs show goes to the tabs of its session while it has tabs, and for a session
// with no tabs it makes none.
#[test]
fn an_answer_whose_files_go_to_the_tabs_of_its_session() {
    let mut sessions = Sessions::default();
    open(&mut sessions, 1, "a.md");
    let a = files("a.md");
    let (session, ticket) = ask(&mut sessions, 1, &a);
    assert_eq!(session, 1, "the question names its session");
    route(&mut sessions, found(3, ticket, &a));
    assert_eq!(
        paths(&sessions, 3),
        None,
        "a session with no tabs gets none"
    );
    route(&mut sessions, found(1, ticket, &a));
    assert_eq!(known(&sessions, &a), Some(Whose::Outside));
}

// TICKET-1, TABS-21: an answer to a question that a newer one made old does not count, also when
// the newer question names the same files again; the answer to the newest one counts.
#[test]
fn an_old_answer_whose_files_does_not_count() {
    let mut sessions = Sessions::default();
    open(&mut sessions, 1, "a.md");
    let (a, b) = (files("a.md"), files("b.md"));
    let (_, old) = ask(&mut sessions, 1, &a);
    ask(&mut sessions, 1, &b);
    let (_, new) = ask(&mut sessions, 1, &a);
    route(&mut sessions, found(1, old, &a));
    assert_eq!(known(&sessions, &a), None, "the answer of the old question");
    route(&mut sessions, found(1, new, &a));
    assert_eq!(known(&sessions, &a), Some(Whose::Outside));
}
