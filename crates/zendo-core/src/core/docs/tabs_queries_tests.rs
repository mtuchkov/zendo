//! The facts of the tabs of the agent sessions and the decisions of the group on them, alone
//! (COMP-4): the root reads plain values and sends messages; it holds no model of the tabs.
use super::super::{Docs, Msg, Out};
use crate::core::docs;
use crate::core::shared::state::LastDoc;
use crate::core::shared::tab_row::{Facts, Files, TabsView, Whose};
use crate::core::shared::tabs_io::{Cmd as TabsCmd, News};
use crate::core::shared::{Task, Ticket};
use crate::core::times;
use std::collections::BTreeSet;
use std::path::PathBuf;

fn send(d: &mut Docs, msg: Msg) -> Vec<Out> {
    d.update(msg, times::now())
}

fn doc(path: &str) -> LastDoc {
    LastDoc {
        path: path.into(),
        ..LastDoc::default()
    }
}

fn view(paths: &[&str], active: usize) -> Option<TabsView> {
    Some(TabsView {
        paths: paths.iter().map(|p| p.to_string()).collect(),
        active,
    })
}

/// The group with the tabs `a.md` and `b.md` of agent session 1, `b.md` active.
fn two_tabs() -> Docs {
    let mut d = Docs::default();
    send(&mut d, Msg::tab_open(1, "a.md".into()));
    send(&mut d, Msg::tab_open(1, "b.md".into()));
    d
}

// TABS-8, TABS-9, TABS-11: the group tells whether a message would open, close or show a tab,
// before the root leaves write mode for it; the probe changes no tab and makes no tabs.
#[test]
fn the_probe_of_a_change_keeps_the_tabs() {
    let d = two_tabs();
    assert!(d.tabs_change(&Msg::tab_step(1, 1)));
    assert!(d.tabs_change(&Msg::tab_close(1)));
    assert!(d.tabs_change(&Msg::tab_show(1, 0)));
    assert!(!d.tabs_change(&Msg::tab_show(1, 1)), "the active tab");
    assert!(!d.tabs_change(&Msg::tab_show(1, 7)), "no such tab");
    assert_eq!(d.tabs_view(1), view(&["a.md", "b.md"], 1));
    assert!(!d.tabs_change(&Msg::tab_close(2)), "a session with no tabs");
    assert_eq!(d.tabs_view(2), None);
    assert!(!d.tabs_change(&Msg::tab_place(1, doc("a.md"))));
}

// TABS-3, TABS-13, HIST-1, HIST-6: the root reads the tabs of each session as plain values: the
// active tab, the saved form for the state, the sessions with tabs, and the documents of the tabs
// and of the history.
#[test]
fn the_facts_of_the_tabs_are_plain_values() {
    let mut d = two_tabs();
    send(&mut d, Msg::tab_open(2, "c.md".into()));
    let to = LastDoc {
        text: Some((4, 0)),
        ..doc("a.md")
    };
    send(&mut d, Msg::tab_move(1, Some(doc("b.md")), to, Some(5)));
    assert_eq!(d.active_tab(1), Some(&doc("b.md")));
    assert_eq!(d.active_tab(3), None);
    assert_eq!(d.tab_sessions().collect::<Vec<_>>(), [1, 2]);
    let saved = d.tabs_saved();
    assert_eq!(saved.keys().copied().collect::<Vec<_>>(), [1, 2]);
    assert_eq!(saved[&1].docs, [doc("a.md"), doc("b.md")]);
    assert_eq!(saved[&1].history.places.len(), 2);
    assert_eq!(
        d.tab_files(),
        [
            (1, "a.md"),
            (1, "b.md"),
            (1, "b.md"),
            (1, "a.md"),
            (2, "c.md")
        ]
    );
    assert_eq!(d.tab_history_paths(1), ["b.md", "a.md"]);
    assert_eq!(d.tab_landing(1, "a.md"), Some(5));
    assert_eq!(d.tab_landing(1, "b.md"), None);
}

// HIST-3, HIST-7: back goes to the place before, past the documents that are gone, and the group
// tells where it went.
#[test]
fn back_tells_where_it_went() {
    let mut d = two_tabs();
    send(
        &mut d,
        Msg::tab_move(1, Some(doc("a.md")), doc("b.md"), None),
    );
    let outs = send(
        &mut d,
        Msg::tab_go(1, false, Some(doc("b.md")), BTreeSet::new()),
    );
    let to = outs.iter().find_map(|o| match o {
        Out::Went { to, .. } => Some(to.clone()),
        _ => None,
    });
    let to = to.flatten().map(|v| v.place.path);
    assert_eq!(to.as_deref(), Some("a.md"));
}

// TABS-24: the document that the note pane shows changes the path of no tab.
#[test]
fn a_shown_document_changes_no_tab() {
    let mut d = Docs::default();
    send(&mut d, Msg::tab_open(1, "a.md".into()));
    send(&mut d, Msg::tab_shown(1, "b.md".into()));
    assert_eq!(d.tabs_view(1), view(&["a.md"], 0));
}

// TABS-1: the user opens a document that no tab holds: a new tab right of the active one holds it.
#[test]
fn an_open_document_with_no_tab_opens_a_tab() {
    let mut d = two_tabs();
    send(&mut d, Msg::tab_of_open(1, "c.md".into()));
    let view = d.tabs_view(1).expect("tabs");
    assert_eq!(
        (view.paths.len(), view.paths.get(view.active)),
        (3, Some(&"c.md".to_string()))
    );
}

// TABS-2: a document opens that another tab holds: that tab becomes active, and the group tells
// its place, where the note pane goes; while the active tab holds it, nothing changes.
#[test]
fn the_tab_of_an_open_document_shows_at_its_place() {
    let mut d = two_tabs();
    let kept = LastDoc {
        row: 5,
        text: Some((9, 2)),
        ..doc("b.md")
    };
    send(&mut d, Msg::tab_place(1, kept.clone()));
    send(&mut d, Msg::tab_show(1, 0));
    let outs = send(&mut d, Msg::tab_of_open(1, "b.md".into()));
    let at = outs.iter().find_map(|o| match o {
        Out::TabAt(place) => Some(place.clone()),
        _ => None,
    });
    assert_eq!(at, Some(kept));
    assert_eq!(d.tabs_view(1), view(&["a.md", "b.md"], 1));
    let again = send(&mut d, Msg::tab_of_open(1, "b.md".into()));
    assert!(!again.iter().any(|o| matches!(o, Out::TabAt(_))));
    let none = send(&mut d, Msg::tab_of_open(1, "z.md".into()));
    assert!(!none.iter().any(|o| matches!(o, Out::TabAt(_))));
}

// TABS-21, TABS-22, TICKET-6, TICKET-7: the tabs of a session ask whose files they show; the
// question waits with its ticket, and its answer gives the class of each tab and the files of the
// rules of git.
#[test]
fn the_colors_of_the_tabs_are_facts_of_the_group() {
    let mut d = two_tabs();
    let files = Files {
        checkout: PathBuf::from("/r"),
        tabs: vec![("a.md".into(), PathBuf::from("/r/a.md"))],
        ..Files::default()
    };
    let outs = send(&mut d, Msg::tabs_follow(1, files.clone()));
    let ticket: Option<Ticket> = outs.iter().find_map(|o| match o {
        Out::Do(docs::Cmd::Tabs { session: 1, ask }) => match ask {
            TabsCmd::Whose { ticket, .. } => Some(*ticket),
            TabsCmd::Files { .. } => None,
        },
        _ => None,
    });
    let ticket = ticket.expect("a question of the tabs");
    let none = send(&mut d, Msg::tabs_follow(2, files.clone()));
    assert!(!none.iter().any(|o| matches!(o, Out::Do(_))), "no tabs ask");
    assert_eq!(d.tabs_view(2), None, "the question makes no tabs");
    assert_eq!(d.tabs_waiting(), [(1, ticket)]);
    let (checkout, file) = (PathBuf::from("/r"), PathBuf::from("/r/a.md"));
    assert_eq!(d.tab_whose(1, &checkout, "a.md", &file), None);
    let facts = Facts {
        inside: true,
        ignored: true,
        ..Facts::default()
    };
    let news = News::Whose {
        session: 1,
        ticket,
        files,
        facts: vec![facts],
        rules: vec![PathBuf::from("/r/.gitignore")],
    };
    send(&mut d, Msg::News(docs::News::Tabs(news)));
    assert!(d.tabs_waiting().is_empty());
    assert_eq!(
        d.tab_whose(1, &checkout, "a.md", &file),
        Some(Whose::Foreign)
    );
    assert_eq!(d.tab_whose(2, &checkout, "a.md", &file), None);
    assert_eq!(d.tab_rules(1), [PathBuf::from("/r/.gitignore")]);
    assert!(d.tab_rules(2).is_empty());
}

// TICKET-7, TABS-13: the tabs of the saved state replace the tabs of each session, and the
// questions of the colors and of the files that wait end with them: the group cancels both.
#[test]
fn the_saved_tabs_end_the_question_that_waits() {
    let mut d = two_tabs();
    let files = Files {
        checkout: PathBuf::from("/r"),
        tabs: vec![("a.md".into(), PathBuf::from("/r/a.md"))],
        ..Files::default()
    };
    send(&mut d, Msg::tabs_follow(1, files));
    let [(1, ticket)] = d.tabs_waiting()[..] else {
        panic!("a question waits");
    };
    let outs = send(
        &mut d,
        Msg::tabs_loaded(Default::default(), Default::default()),
    );
    assert!(
        matches!(
            &outs[..],
            [
                Out::TabsCancel { task: Task::TabsWhose(1), ticket: t },
                Out::TabsCancel { task: Task::TabsFiles(1), .. },
            ] if *t == ticket
        ),
        "{outs:?}"
    );
    assert!(d.tabs_waiting().is_empty());
    let again = send(
        &mut d,
        Msg::tabs_loaded(Default::default(), Default::default()),
    );
    assert!(again.is_empty(), "nothing waits");
}
