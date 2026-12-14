//! The tabs of each agent session, alone (COMP-4).
use super::*;
use crate::core::tabs::saved::Saved;
use crate::core::tabs::whose::{Facts, Files};
use std::path::PathBuf;

fn open(sessions: &mut Sessions, session: usize, path: &str) -> Vec<Out> {
    sessions.update(Msg::Of {
        session,
        msg: SessionMsg::Open(path.into()),
    })
}

fn paths(sessions: &Sessions, session: usize) -> Option<Vec<String>> {
    sessions.of(session).map(|t| t.view().paths)
}

fn saved(paths: &[&str]) -> Saved {
    let doc = |p: &&str| crate::setup::state::LastDoc {
        path: (*p).into(),
        ..Default::default()
    };
    Saved {
        docs: paths.iter().map(doc).collect(),
        ..Saved::default()
    }
}

// TABS-3: each agent session has tabs of its own; a message of one session gives the out of its
// tabs, and the tabs of the other sessions stay.
#[test]
fn a_message_goes_to_the_tabs_of_its_session() {
    let mut sessions = Sessions::default();
    assert_eq!(open(&mut sessions, 1, "a.md"), vec![Out::Changed]);
    assert_eq!(open(&mut sessions, 2, "b.md"), vec![Out::Changed]);
    assert_eq!(open(&mut sessions, 1, "a.md"), vec![Out::Same]);
    assert_eq!(paths(&sessions, 1), Some(vec!["a.md".to_string()]));
    assert_eq!(paths(&sessions, 2), Some(vec!["b.md".to_string()]));
    assert_eq!(
        sessions
            .all()
            .map(|(session, _)| session)
            .collect::<Vec<_>>(),
        vec![1, 2]
    );
}

// TABS-13: the tabs of the saved state replace the tabs of each session: a session that the state
// does not name has no tabs after it.
#[test]
fn the_saved_tabs_replace_the_tabs() {
    let mut sessions = Sessions::default();
    open(&mut sessions, 1, "a.md");
    let state = std::collections::BTreeMap::from([(2, saved(&["b.md", "c.md"]))]);
    assert!(sessions.update(Msg::Loaded(state)).is_empty());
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
    assert!(sessions.update(renamed).is_empty());
    assert_eq!(paths(&sessions, 1), Some(vec!["b.md".to_string()]));
    assert_eq!(
        paths(&sessions, 2),
        Some(vec!["a.md".to_string()]),
        "a session that the rename does not name"
    );
    assert_eq!(paths(&sessions, 3), None, "a session with no tabs");
}

// TABS-21, TABS-22, TICKET-1: the answer whose files the tabs show goes to the tabs of its session
// while it has tabs; for a session with no tabs it makes none.
#[test]
fn an_answer_whose_files_go_to_the_tabs_of_its_session() {
    let mut sessions = Sessions::default();
    open(&mut sessions, 1, "a.md");
    let files = Files {
        checkout: PathBuf::from("/r"),
        tabs: vec![("a.md".into(), PathBuf::from("/r/a.md"))],
        ..Files::default()
    };
    let follow = Msg::Of {
        session: 1,
        msg: SessionMsg::Whose(crate::core::tabs::whose::Msg::Follow(files.clone())),
    };
    let Some(Out::Ask {
        ask: crate::core::tabs::Cmd::Whose { ticket, .. },
        ..
    }) = sessions.update(follow).pop()
    else {
        panic!("a question")
    };
    let found = |session| {
        Msg::News(News::Whose {
            session,
            ticket,
            files: files.clone(),
            facts: vec![Facts::default()],
            rules: Vec::new(),
        })
    };
    sessions.update(found(3));
    assert_eq!(
        paths(&sessions, 3),
        None,
        "a session with no tabs gets none"
    );
    sessions.update(found(1));
    let whose = sessions
        .of(1)
        .and_then(|t| t.whose().of(&files.checkout, "a.md", &files.tabs[0].1));
    assert_eq!(whose, Some(crate::core::tabs::whose::Whose::Outside));
}
