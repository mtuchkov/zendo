use super::SessionMsg as Msg;
use super::saved::Saved;
use super::{Cmd, LastDoc, Out, Tabs, View};
use crate::core::shared::Ticket;

/// The message changed the tabs.
fn did(t: &mut Tabs, msg: Msg) -> bool {
    t.update(msg) == Out::Changed
}

/// A link opens `path`, with each text saved.
fn open(path: &str) -> Msg {
    Msg::Open {
        path: path.into(),
        unsaved: Default::default(),
    }
}

/// The place where back goes from `here`, with no document gone.
fn back(t: &mut Tabs, here: Option<LastDoc>) -> Option<LastDoc> {
    if let Out::Went(went) = t.update(Msg::Go {
        forward: false,
        here,
        gone: Default::default(),
    }) {
        went.to.map(|v| v.place)
    } else {
        None
    }
}

/// A move of the history from `from` to the line `line`, from 1, of `to`.
fn go_to(t: &mut Tabs, from: LastDoc, to: &str, line: u32) {
    let to = LastDoc {
        path: to.into(),
        text: Some((line as usize - 1, 0)),
        ..LastDoc::default()
    };
    t.update(Msg::Move {
        from: Some(from),
        to,
        landed: Some(line),
    });
}

/// The tabs after the state file kept them and a start read them.
fn restarted(t: &Tabs) -> Tabs {
    let saved: Saved = serde_json::from_str(&serde_json::to_string(&t.saved()).unwrap()).unwrap();
    Tabs::from(&saved)
}

fn doc(p: &str) -> LastDoc {
    LastDoc {
        path: p.into(),
        ..LastDoc::default()
    }
}

fn paths(t: &Tabs) -> Vec<&str> {
    t.docs.iter().map(|d| d.path.as_str()).collect()
}

fn tabs(ps: &[&str], active: usize) -> Tabs {
    Tabs {
        docs: ps.iter().map(|p| doc(p)).collect(),
        active,
        ..Tabs::default()
    }
}

#[test]
fn a_tab_keeps_its_path_and_takes_only_its_place() {
    // TABS-24: the document on the screen changes no path of a tab; the active tab takes the place
    // of its own document only. TABS-1: with no tab, the document on the screen is the first tab.
    let mut t = Tabs::default();
    t.update(Msg::Place(doc("a.md")));
    assert_eq!((paths(&t), t.active), (vec!["a.md"], 0));
    t.update(Msg::Place(LastDoc {
        path: "b.md".into(),
        row: 5,
        ..LastDoc::default()
    }));
    assert_eq!(
        (paths(&t), t.active().map(|d| d.row)),
        (vec!["a.md"], Some(0))
    );
    t.update(Msg::Place(LastDoc {
        path: "a.md".into(),
        scroll: 3,
        row: 5,
        col: 1,
        ..LastDoc::default()
    }));
    assert_eq!(
        t.active().map(|d| (d.scroll, d.row, d.col)),
        Some((3, 5, 1))
    );
}

#[test]
fn a_link_opens_a_tab_right_of_the_active_one() {
    // TABS-1
    let mut t = tabs(&["a.md", "c.md"], 0);
    assert!(did(&mut t, open("b.md")));
    assert_eq!((paths(&t), t.active), (vec!["a.md", "b.md", "c.md"], 1));
}

#[test]
fn a_second_open_shows_the_tab_that_is_open() {
    // TABS-2
    let mut t = tabs(&["a.md", "b.md", "c.md"], 2);
    assert!(!did(&mut t, open("a.md")));
    assert_eq!((paths(&t).len(), t.active), (3, 0));
}

#[test]
fn next_and_previous_go_around() {
    // TABS-8
    let mut t = tabs(&["a", "b", "c"], 2);
    t.update(Msg::Step(1));
    assert_eq!(t.active, 0);
    t.update(Msg::Step(-1));
    assert_eq!(t.active, 2);
    let mut empty = Tabs::default();
    empty.update(Msg::Step(1));
    assert_eq!(empty.active, 0);
}

#[test]
fn close_shows_the_neighbour_and_keeps_the_last_tab() {
    // TABS-9
    let mut t = tabs(&["a", "b", "c"], 1);
    assert!(did(&mut t, Msg::Close));
    assert_eq!((paths(&t), t.active), (vec!["a", "c"], 1));
    assert!(did(&mut t, Msg::Close));
    assert_eq!((paths(&t), t.active), (vec!["a"], 0));
    assert!(!did(&mut t, Msg::Close), "the last tab does not close");
    assert_eq!(paths(&t), vec!["a"]);
}

#[test]
fn a_rename_changes_each_tab_of_the_file() {
    // TABS-14
    let mut t = tabs(&["a", "b", "a"], 0);
    t.update(Msg::Rename {
        old: "a".into(),
        new: "z".into(),
    });
    assert_eq!(paths(&t), vec!["z", "b", "z"]);
}

#[test]
fn an_active_index_past_the_end_is_the_last_tab() {
    // TABS-13: a state file that an older zendo or a hand edit left.
    let mut t = tabs(&["a", "b"], 7);
    assert_eq!(t.active().map(|d| d.path.as_str()), Some("b"));
    t.update(Msg::Place(LastDoc { row: 4, ..doc("b") }));
    assert_eq!(t.active().map(|d| d.row), Some(4));
}

#[test]
fn the_history_goes_back_one_step_at_a_time_and_stays() {
    // JUMP-2, JUMP-4, HIST-3, HIST-6: the button stands at the line of the last move that is left,
    // and the history stays after a restart, with the tabs.
    let mut t = tabs(&["a"], 0);
    let at = |row| LastDoc {
        path: "a".into(),
        row,
        ..LastDoc::default()
    };
    go_to(&mut t, at(1), "a", 10);
    go_to(&mut t, at(9), "a", 20);
    assert_eq!(t.history().landing("a"), Some(20));
    let kept = restarted(&t);
    assert_eq!(
        kept.history(),
        t.history(),
        "the history stays after a restart"
    );
    assert_eq!(back(&mut t, Some(at(19))).map(|d| d.row), Some(9));
    assert_eq!(t.history().landing("a"), Some(10));
    assert!(t.history().landing("b").is_none());
}

#[test]
fn a_rename_changes_the_places_of_the_history() {
    // HIST-8, TABS-14 (B4B-223, B4B-244): the places of a file, and of a file in a renamed folder,
    // follow the rename; a folder `docs/fx` beside it keeps its name.
    let mut t = tabs(&["a"], 0);
    go_to(
        &mut t,
        LastDoc {
            path: "a".into(),
            ..LastDoc::default()
        },
        "a",
        4,
    );
    t.update(Msg::Rename {
        old: "a".into(),
        new: "z".into(),
    });
    assert_eq!(t.history().landing("z"), Some(4));
    let mut t = Tabs::default();
    go_to(
        &mut t,
        LastDoc {
            path: "docs/fx/a.md".into(),
            ..LastDoc::default()
        },
        "docs/f/a.md",
        10,
    );
    t.update(Msg::Rename {
        old: "docs/f".into(),
        new: "docs/g".into(),
    });
    assert!(
        t.history().landing("docs/f/a.md").is_none(),
        "the old name has no way back"
    );
    assert_eq!(t.history().landing("docs/g/a.md"), Some(10));
    assert_eq!(
        back(&mut t, None).map(|d| d.path),
        Some("docs/fx/a.md".to_string())
    );
}

#[test]
fn a_thirteenth_tab_closes_the_tab_unused_the_longest() {
    // TABS-17: at most 12 tabs; the new tab takes the place of the tab that was active the longest
    // time ago, never of the active one.
    let mut t = Tabs::default();
    let names: Vec<String> = (0..12).map(|i| format!("d{i}")).collect();
    names.iter().for_each(|n| {
        did(&mut t, open(n));
    });
    assert_eq!(t.docs.len(), 12);
    did(&mut t, Msg::Show(0));
    did(&mut t, Msg::Show(11));
    assert!(did(&mut t, open("new")));
    assert_eq!(t.docs.len(), 12);
    assert!(
        !paths(&t).contains(&"d1"),
        "d1 was unused the longest: {:?}",
        paths(&t)
    );
    assert!(paths(&t).contains(&"d0") && paths(&t).contains(&"d11"));
    assert_eq!(t.active().map(|d| d.path.as_str()), Some("new"));
}

#[test]
fn tabs_of_an_older_state_file_have_no_use_times() {
    // TABS-13, TABS-17: a state file without the use times still opens and closes tabs.
    let saved: Saved =
        serde_json::from_str(r#"{"docs":[{"path":"a"},{"path":"b"}],"active":1}"#).unwrap();
    let mut t = Tabs::from(&saved);
    for i in 0..11 {
        did(&mut t, open(&format!("n{i}")));
    }
    assert_eq!(t.docs.len(), 12);
    assert!(did(&mut t, Msg::Close));
    assert_eq!(t.docs.len(), 11);
}

#[test]
fn show_makes_a_tab_active() {
    // TABS-8
    let mut t = tabs(&["a", "b"], 0);
    assert!(did(&mut t, Msg::Show(1)));
    assert_eq!(t.active, 1);
    assert!(!did(&mut t, Msg::Show(1)), "already active");
    assert!(!did(&mut t, Msg::Show(5)), "no such tab");
}

#[test]
fn an_old_state_with_more_than_twelve_tabs_gets_twelve() {
    // TABS-17: a state file of an older zendo can hold more tabs.
    let names: Vec<String> = (0..15).map(|i| format!("d{i}")).collect();
    let mut t = tabs(&names.iter().map(String::as_str).collect::<Vec<_>>(), 14);
    did(&mut t, open("new"));
    assert_eq!(t.docs.len(), 12);
    assert_eq!(t.active().map(|d| d.path.as_str()), Some("new"));
}

#[test]
fn a_document_that_another_tab_holds_changes_no_tab() {
    // TABS-24: the place of a document that another tab holds changes no tab.
    let mut t = tabs(&["a", "b", "c"], 0);
    t.update(Msg::Place(doc("c")));
    assert_eq!((paths(&t), t.active), (vec!["a", "b", "c"], 0));
}

#[test]
fn an_old_state_with_two_tabs_of_a_document_keeps_one() {
    // TABS-29: a state file of an older zendo can hold a document twice.
    let t = Tabs::from(&tabs(&["a", "b", "a", "c"], 2).saved());
    assert_eq!((paths(&t), t.active), (vec!["a", "b", "c"], 0));
}

#[test]
fn a_tab_closes_by_its_index() {
    // TABS-20: a tab other than the active one closes, and the active tab stays; the active one
    // closes as `close` does; the last tab stays.
    let mut t = tabs(&["a", "b", "c"], 2);
    assert!(did(&mut t, Msg::CloseAt(0)));
    assert_eq!(
        (paths(&t), t.active().map(|d| d.path.as_str())),
        (vec!["b", "c"], Some("c"))
    );
    assert!(did(&mut t, Msg::CloseAt(1)));
    assert_eq!((paths(&t), t.active), (vec!["b"], 0));
    assert!(!did(&mut t, Msg::CloseAt(0)), "the last tab stays");
    assert!(!did(&mut t, Msg::CloseAt(5)));
}

#[test]
fn the_cross_of_a_copy_closes_the_copy() {
    // TABS-20: the `×` of a second tab of the same document, as an old state file can hold, closes
    // that tab only, and the active tab keeps its document.
    let mut t = tabs(&["a.md", "b.md", "b.md"], 2);
    assert!(did(&mut t, Msg::CloseAt(1)));
    assert_eq!((paths(&t), t.index()), (vec!["a.md", "b.md"], 1));
}

#[test]
fn a_definition_in_another_tab_leads_back_to_the_tab_of_the_name() {
    // NAV-3, HIST-3, HIST-8: back from the document of a definition leads to the place of the name
    // in another document, one step at a time, and follows a rename of either document.
    let mut t = tabs(&["src/main.rs", "src/store.rs"], 1);
    let from = LastDoc {
        path: "src/main.rs".into(),
        row: 3,
        col: 8,
        ..LastDoc::default()
    };
    go_to(&mut t, from, "src/store.rs", 7);
    assert_eq!(t.history().landing("src/store.rs"), Some(7));
    assert!(
        t.history().landing("src/main.rs").is_none(),
        "the button stands in the document of the definition"
    );
    t.update(Msg::Rename {
        old: "src/main.rs".into(),
        new: "src/app.rs".into(),
    });
    let place = back(&mut t, None).expect("the way back");
    assert_eq!(
        (place.path.as_str(), place.row, place.col),
        ("src/app.rs", 3, 8)
    );
    assert!(back(&mut t, None).is_none());
}

#[test]
fn the_view_gives_the_paths_and_the_active_tab() {
    // TABS-5, TABS-12: what the tab row draws: the path of each tab, and the active one, within
    // the tabs.
    let t = tabs(&["a.md", "b.md"], 5);
    assert_eq!(
        t.view(),
        View {
            paths: vec!["a.md".into(), "b.md".into()],
            active: 1
        }
    );
    assert_eq!(Tabs::default().view(), View::default());
}

#[test]
fn a_delete_closes_the_tabs_of_its_files_and_keeps_the_last_tab() {
    // TABS-33: a delete of a folder closes the tabs of its files; the active tab moves to a tab
    // that stays; a session whose tabs all go keeps its last tab.
    let mut t = tabs(&["d/a", "x", "d/b", "dd"], 2);
    assert!(did(&mut t, Msg::Delete("d".into())));
    assert_eq!(paths(&t), vec!["x", "dd"]);
    assert_eq!(t.active().map(|d| d.path.as_str()), Some("dd"));
    let mut t = tabs(&["d/a", "d/b"], 0);
    did(&mut t, Msg::Delete("d".into()));
    assert_eq!(paths(&t), vec!["d/a"]);
}

/// The question which file each tab holds: its ticket.
fn ask_files(t: &mut Tabs) -> Ticket {
    match t.update(Msg::AskFiles(Vec::new())) {
        Out::Ask {
            ask: Cmd::Files { ticket, .. },
            ..
        } => ticket,
        out => panic!("no question: {out:?}"),
    }
}

/// The answer to the question `ticket`: the tabs hold these files.
fn told(ticket: Ticket, files: &[(&str, Option<&str>)]) -> Msg {
    let file = |(path, file): &(&str, Option<&str>)| (path.to_string(), file.map(str::to_string));
    Msg::Files {
        ticket,
        files: files.iter().map(file).collect(),
    }
}

#[test]
fn two_paths_of_one_file_are_one_tab() {
    // TABS-29: the runtime tells that the new tab `link` holds the file of the tab `a`: `link`
    // closes, and `a` is active in its place; files that are not there merge nothing.
    let mut t = tabs(&["a", "b", "c"], 1);
    did(&mut t, open("link"));
    let ticket = ask_files(&mut t);
    let files = [
        ("a", Some("1:7")),
        ("b", None),
        ("link", Some("1:7")),
        ("c", None),
    ];
    assert!(did(&mut t, told(ticket, &files)));
    assert_eq!(
        (paths(&t), t.active().map(|d| d.path.as_str())),
        (vec!["a", "b", "c"], Some("a"))
    );
}

#[test]
fn two_tabs_of_one_file_beside_the_active_one_keep_the_left_one() {
    // TABS-29: tabs of a state file of an older zendo: the active tab stays active.
    let mut t = tabs(&["a", "b", "link"], 1);
    let ticket = ask_files(&mut t);
    let files = [
        ("a", Some("1:7")),
        ("b", Some("1:8")),
        ("link", Some("1:7")),
    ];
    assert!(did(&mut t, told(ticket, &files)));
    assert_eq!(
        (paths(&t), t.active().map(|d| d.path.as_str())),
        (vec!["a", "b"], Some("b"))
    );
}

#[test]
fn a_tab_that_was_there_stays_when_another_one_opened_since() {
    // TABS-29, TABS-25: the user opens `link`, a second path of `a`, and then `c` before the
    // answer: `a` was there with its place, so `link` closes.
    let mut t = tabs(&["x", "a"], 0);
    let ticket = ask_files(&mut t);
    did(&mut t, told(ticket, &[]));
    did(&mut t, open("link"));
    ask_files(&mut t);
    did(&mut t, open("c"));
    let ticket = ask_files(&mut t);
    assert_eq!(paths(&t), vec!["x", "link", "c", "a"]);
    assert!(did(
        &mut t,
        told(ticket, &[("a", Some("1:7")), ("link", Some("1:7"))])
    ));
    assert_eq!(
        (paths(&t), t.active().map(|d| d.path.as_str())),
        (vec!["x", "c", "a"], Some("c"))
    );
}

#[test]
fn an_old_answer_of_the_files_changes_no_tab() {
    // TABS-29, TICKET-1: a newer question makes the older one old, and an answer counts once.
    let mut t = tabs(&["a", "b"], 1);
    let same = [("a", Some("1:7")), ("b", Some("1:7"))];
    let two = [("a", Some("1:7")), ("b", Some("1:8"))];
    let old = ask_files(&mut t);
    let new = ask_files(&mut t);
    assert!(!did(&mut t, told(old, &same)), "the older question");
    assert!(!did(&mut t, told(new, &two)), "two files");
    assert!(!did(&mut t, told(new, &same)), "a second answer");
    assert_eq!(paths(&t), vec!["a", "b"]);
}

#[test]
fn a_new_file_with_the_inode_of_a_gone_file_keeps_its_tab() {
    // TABS-29: the disk gives the inode of a deleted file to a new file: they are two files, and
    // the tab of the new one stays beside the last tab, whose file is gone (TABS-33).
    let mut t = tabs(&["a"], 0);
    let ticket = ask_files(&mut t);
    did(&mut t, told(ticket, &[("a", Some("1:7"))]));
    did(&mut t, Msg::Delete("a".into()));
    did(&mut t, open("new"));
    let ticket = ask_files(&mut t);
    did(&mut t, told(ticket, &[("a", None), ("new", Some("1:7"))]));
    assert_eq!(
        (paths(&t), t.active().map(|d| d.path.as_str())),
        (vec!["a", "new"], Some("new"))
    );
}

#[test]
fn a_tab_left_in_write_mode_keeps_it_through_its_place() {
    // TABS-11, TABS-25: write mode ends when the user leaves the tab, and the place of read mode
    // goes into it: the tab comes back in write mode. The next tab does not.
    let mut t = tabs(&["a", "b"], 0);
    did(&mut t, Msg::Leave);
    did(&mut t, Msg::Place(doc("a")));
    did(&mut t, Msg::Show(1));
    did(&mut t, Msg::Place(doc("b")));
    let write: Vec<bool> = t.docs().iter().map(|d| d.write).collect();
    assert_eq!(write, [true, false]);
}

#[test]
fn a_move_onto_the_path_of_a_tab_closes_that_tab() {
    // TABS-32: `a` moves to `b`, whose tab says that its file is not there: the tab of `b` closes,
    // and the moved tab is active where it was.
    let mut t = tabs(&["a", "b", "c"], 1);
    t.update(Msg::Rename {
        old: "a".into(),
        new: "b".into(),
    });
    assert_eq!(
        (paths(&t), t.active().map(|d| d.path.as_str())),
        (vec!["b", "c"], Some("b"))
    );
}
