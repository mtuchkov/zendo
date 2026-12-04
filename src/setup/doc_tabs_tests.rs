use super::*;

fn doc(p: &str) -> LastDoc {
    LastDoc { path: p.into(), ..LastDoc::default() }
}

fn paths(t: &Tabs) -> Vec<&str> {
    t.docs.iter().map(|d| d.path.as_str()).collect()
}

fn tabs(ps: &[&str], active: usize) -> Tabs {
    Tabs { docs: ps.iter().map(|p| doc(p)).collect(), active, ..Tabs::default() }
}

#[test]
fn the_open_document_is_the_active_tab() {
    // TABS-4: the tree, find and the notes list change the document of the active tab.
    let mut t = Tabs::default();
    t.sync(&doc("a.md"));
    assert_eq!((paths(&t), t.active), (vec!["a.md"], 0));
    t.sync(&LastDoc { path: "b.md".into(), scroll: 3, row: 5, col: 1, ..LastDoc::default() });
    assert_eq!(paths(&t), vec!["b.md"]);
    assert_eq!(t.active().map(|d| d.row), Some(5));
}

#[test]
fn a_link_opens_a_tab_right_of_the_active_one() {
    // TABS-1
    let mut t = tabs(&["a.md", "c.md"], 0);
    assert!(t.open("b.md"));
    assert_eq!((paths(&t), t.active), (vec!["a.md", "b.md", "c.md"], 1));
}

#[test]
fn a_second_open_shows_the_tab_that_is_open() {
    // TABS-2
    let mut t = tabs(&["a.md", "b.md", "c.md"], 2);
    assert!(!t.open("a.md"));
    assert_eq!((paths(&t).len(), t.active), (3, 0));
}

#[test]
fn next_and_previous_go_around() {
    // TABS-8
    let mut t = tabs(&["a", "b", "c"], 2);
    t.step(1);
    assert_eq!(t.active, 0);
    t.step(-1);
    assert_eq!(t.active, 2);
    let mut empty = Tabs::default();
    empty.step(1);
    assert_eq!(empty.active, 0);
}

#[test]
fn close_shows_the_neighbour_and_keeps_the_last_tab() {
    // TABS-9
    let mut t = tabs(&["a", "b", "c"], 1);
    assert!(t.close());
    assert_eq!((paths(&t), t.active), (vec!["a", "c"], 1));
    assert!(t.close());
    assert_eq!((paths(&t), t.active), (vec!["a"], 0));
    assert!(!t.close(), "the last tab does not close");
    assert_eq!(paths(&t), vec!["a"]);
}

#[test]
fn a_rename_changes_each_tab_of_the_file() {
    // TABS-14
    let mut t = tabs(&["a", "b", "a"], 0);
    t.rename("a", "z");
    assert_eq!(paths(&t), vec!["z", "b", "z"]);
}

#[test]
fn an_active_index_past_the_end_is_the_last_tab() {
    // TABS-13: a state file that an older zendo or a hand edit left.
    let mut t = tabs(&["a", "b"], 7);
    assert_eq!(t.active().map(|d| d.path.as_str()), Some("b"));
    t.sync(&doc("c"));
    assert_eq!(paths(&t), vec!["a", "c"]);
}

#[test]
fn jumps_go_back_one_at_a_time_and_do_not_stay() {
    // JUMP-2, JUMP-4, JUMP-5
    let mut t = tabs(&["a"], 0);
    let jump = |row, line| Jump { back: LastDoc { path: "a".into(), row, ..LastDoc::default() }, line };
    t.push_jump(jump(1, 10));
    t.push_jump(jump(9, 20));
    assert_eq!(t.last_jump("a").map(|j| j.line), Some(20));
    assert_eq!(t.pop_jump("a").map(|j| j.back.row), Some(9));
    assert_eq!(t.last_jump("a").map(|j| j.line), Some(10));
    assert!(t.last_jump("b").is_none());
    let kept: Tabs = serde_json::from_str(&serde_json::to_string(&t).unwrap()).unwrap();
    assert!(kept.last_jump("a").is_none(), "no jump after a restart");
}

#[test]
fn a_rename_keeps_the_jumps() {
    // JUMP-5, TABS-14
    let mut t = tabs(&["a"], 0);
    t.push_jump(Jump { back: LastDoc { path: "a".into(), ..LastDoc::default() }, line: 4 });
    t.rename("a", "z");
    assert_eq!(t.last_jump("z").map(|j| (j.line, j.back.path.as_str())), Some((4, "z")));
}

#[test]
fn a_thirteenth_tab_closes_the_tab_unused_the_longest() {
    // TABS-17: at most 12 tabs; the new tab takes the place of the tab that was active the longest
    // time ago, never of the active one.
    let mut t = Tabs::default();
    let names: Vec<String> = (0..12).map(|i| format!("d{i}")).collect();
    names.iter().for_each(|n| {
        t.open(n);
    });
    assert_eq!(t.docs.len(), 12);
    t.show(0);
    t.show(11);
    assert!(t.open("new"));
    assert_eq!(t.docs.len(), 12);
    assert!(!paths(&t).contains(&"d1"), "d1 was unused the longest: {:?}", paths(&t));
    assert!(paths(&t).contains(&"d0") && paths(&t).contains(&"d11"));
    assert_eq!(t.active().map(|d| d.path.as_str()), Some("new"));
}

#[test]
fn tabs_of_an_older_state_file_have_no_use_times() {
    // TABS-13, TABS-17: a state file without the use times still opens and closes tabs.
    let mut t: Tabs = serde_json::from_str(r#"{"docs":[{"path":"a"},{"path":"b"}],"active":1}"#).unwrap();
    for i in 0..11 {
        t.open(&format!("n{i}"));
    }
    assert_eq!(t.docs.len(), 12);
    assert!(t.close());
    assert_eq!(t.docs.len(), 11);
}

#[test]
fn show_makes_a_tab_active() {
    // TABS-8
    let mut t = tabs(&["a", "b"], 0);
    assert!(t.show(1));
    assert_eq!(t.active, 1);
    assert!(!t.show(1), "already active");
    assert!(!t.show(5), "no such tab");
}

#[test]
fn an_old_state_with_more_than_twelve_tabs_gets_twelve() {
    // TABS-17: a state file of an older zendo can hold more tabs.
    let names: Vec<String> = (0..15).map(|i| format!("d{i}")).collect();
    let mut t = tabs(&names.iter().map(String::as_str).collect::<Vec<_>>(), 14);
    t.open("new");
    assert_eq!(t.docs.len(), 12);
    assert_eq!(t.active().map(|d| d.path.as_str()), Some("new"));
}

#[test]
fn a_document_that_another_tab_holds_makes_that_tab_active() {
    // TABS-2, TABS-4: no two tabs hold the same document.
    let mut t = tabs(&["a", "b", "c"], 0);
    t.sync(&doc("c"));
    assert_eq!((paths(&t), t.active), (vec!["a", "b", "c"], 2));
}

#[test]
fn an_old_state_with_two_tabs_of_a_document_keeps_one() {
    // TABS-2, TABS-4: a state file of an older zendo can hold a document twice.
    let mut t = tabs(&["a", "b", "a", "c"], 2);
    t.sync(&doc("a"));
    assert_eq!((paths(&t), t.active), (vec!["a", "b", "c"], 0));
}

#[test]
fn a_tab_closes_by_its_index() {
    // TABS-20: a tab other than the active one closes, and the active tab stays; the active one
    // closes as `close` does; the last tab stays.
    let mut t = tabs(&["a", "b", "c"], 2);
    assert!(t.close_at(0));
    assert_eq!((paths(&t), t.active().map(|d| d.path.as_str())), (vec!["b", "c"], Some("c")));
    assert!(t.close_at(1));
    assert_eq!((paths(&t), t.active), (vec!["b"], 0));
    assert!(!t.close_at(0), "the last tab stays");
    assert!(!t.close_at(5));
}

#[test]
fn the_cross_of_a_copy_closes_the_copy() {
    // TABS-20: the `×` of a second tab of the same document, as an old state file can hold, closes
    // that tab only, and the active tab keeps its document.
    let mut t = tabs(&["a.md", "b.md", "b.md"], 2);
    assert!(t.close_at(1));
    assert_eq!((paths(&t), t.index()), (vec!["a.md", "b.md"], 1));
}
