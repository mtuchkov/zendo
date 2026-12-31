//! What the docs group decides of the tabs with its library and its writes, alone (COMP-4).
use crate::core::docs::{Cmd, Docs, Msg, Out};
use crate::core::shared::disk::Seen;
use crate::core::shared::{Task, Ticket, tabs_io};
use crate::core::times;
use std::path::{Path, PathBuf};

fn send(d: &mut Docs, msg: Msg) -> Vec<Out> {
    d.update(msg, times::now())
}

/// The group of the repository `/r`, where agent session 1 has a worktree.
fn docs() -> Docs {
    let mut d = Docs::of("/r".into(), "/r/docs/notes".into(), times::now());
    let seen = Seen {
        worktrees: [1].into(),
        ..Default::default()
    };
    send(&mut d, Msg::library_seen(Box::new(seen)));
    d
}

fn open(d: &mut Docs, session: usize, key: &str) -> Vec<Out> {
    send(d, Msg::tab_open(session, key.into()))
}

fn paths(d: &Docs, session: usize) -> Vec<String> {
    d.tabs_view(session).unwrap_or_default().paths
}

/// A write of `path` runs: its text is not saved.
fn unsaved(d: &mut Docs, path: &str) {
    let msg = Msg::Write {
        path: path.into(),
        body: "text".into(),
        new: false,
    };
    send(d, msg);
    assert_eq!(d.writes_running(), [PathBuf::from(path)]);
}

// TABS-14 (B4B-223, B4A-1): a rename of a folder in zendo changes the tabs under it in the sessions
// whose checkout holds it; the tab of another folder stays.
#[test]
fn a_rename_changes_the_tabs_of_its_checkout() {
    let mut d = docs();
    open(&mut d, 0, "docs/f/a.md");
    open(&mut d, 1, "docs/f/a.md");
    open(&mut d, 2, "docs/fx/a.md");
    let outs = send(
        &mut d,
        Msg::tabs_renamed("/r/docs/f".into(), "/r/docs/g".into()),
    );
    assert!(outs.iter().any(|o| matches!(o, Out::TabsRenamed)));
    assert_eq!(paths(&d, 0), ["docs/g/a.md"]);
    assert_eq!(paths(&d, 1), ["docs/f/a.md"], "the worktree");
    assert_eq!(paths(&d, 2), ["docs/fx/a.md"], "another folder");
    send(
        &mut d,
        Msg::tabs_renamed(
            "/r/.worktrees/1/docs/f/a.md".into(),
            "/r/.worktrees/1/docs/f/b.md".into(),
        ),
    );
    assert_eq!(paths(&d, 1), ["docs/f/b.md"]);
}

// TABS-14, B4A-1: the checkout of a session holds a file also when its path goes through `.` or
// `..`: the path names the file.
#[test]
fn a_checkout_holds_a_path_through_dot_dot() {
    let d = docs();
    assert!(d.holds(0, Path::new("/r/docs/../docs/a.md")));
    assert!(d.holds(0, Path::new("/r/docs/./a.md")));
    assert!(!d.holds(1, Path::new("/r/docs/a.md")));
    assert!(d.holds(1, Path::new("/x/a.md")), "outside the repository");
}

// TABS-33: a delete in zendo closes the tabs of the sessions whose checkout holds the file.
#[test]
fn a_delete_closes_the_tabs_of_its_checkout() {
    let mut d = docs();
    for session in [0, 1] {
        open(&mut d, session, "a.md");
        open(&mut d, session, "b.md");
    }
    send(&mut d, Msg::tabs_deleted("/r/a.md".into()));
    assert_eq!(paths(&d, 0), ["b.md"]);
    assert_eq!(paths(&d, 1), ["a.md", "b.md"]);
}

// TABS-17: the limit closes no tab whose text is not saved: the group knows its writes, and each
// way to open a tab takes them.
#[test]
fn the_limit_keeps_a_tab_with_unsaved_text() {
    for of_open in [false, true] {
        let mut d = docs();
        open(&mut d, 0, "a.md");
        unsaved(&mut d, "/r/a.md");
        for i in 0..12 {
            let key = format!("n{i}.md");
            if of_open {
                send(&mut d, Msg::tab_of_open(0, key));
            } else {
                open(&mut d, 0, &key);
            }
        }
        let paths = paths(&d, 0);
        assert_eq!(paths.len(), 12, "{paths:?}");
        assert!(paths.contains(&"a.md".to_string()), "{paths:?}");
        assert!(!paths.contains(&"n0.md".to_string()), "{paths:?}");
    }
}

// TABS-32: a tab of the target with text that is not saved holds a move, in the checkout of its
// session only.
#[test]
fn a_tab_with_unsaved_text_holds_a_move_onto_it() {
    let mut d = docs();
    open(&mut d, 0, "a.md");
    assert_eq!(d.move_blocked(Path::new("/r/a.md")), None, "saved");
    unsaved(&mut d, "/r/a.md");
    let why = d.move_blocked(Path::new("/r/a.md")).unwrap_or_default();
    assert!(why.contains("a.md") && why.contains("not saved"), "{why}");
    assert_eq!(d.move_blocked(Path::new("/r/b.md")), None);
    assert_eq!(d.move_blocked(Path::new("/r/.worktrees/1/a.md")), None);
}

// TABS-32: a move of a folder onto the path of tabs waits for each of them that is not saved.
#[test]
fn a_tab_with_unsaved_text_holds_a_move_of_a_folder_onto_it() {
    let mut d = docs();
    open(&mut d, 0, "g/a.md");
    unsaved(&mut d, "/r/g/a.md");
    let why = d.move_blocked(Path::new("/r/g")).unwrap_or_default();
    assert!(why.contains("g/a.md"), "{why}");
    assert_eq!(d.move_blocked(Path::new("/r/ga")), None);
}

// TABS-29: a new tab asks which file each tab of its session holds, in the checkout of the
// session; the first tab and a tab that is there ask nothing.
#[test]
fn a_new_tab_asks_for_the_file_of_each_tab() {
    let asked = |outs: Vec<Out>| {
        outs.into_iter().find_map(|out| match out {
            Out::Do(Cmd::Tabs {
                session: 1,
                ask: tabs_io::Cmd::Files { tabs, .. },
            }) => Some(tabs),
            _ => None,
        })
    };
    let mut d = docs();
    assert_eq!(asked(open(&mut d, 1, "a.md")), None, "one tab");
    let want = vec![
        ("a.md".to_string(), PathBuf::from("/r/.worktrees/1/a.md")),
        ("/x/b.md".to_string(), PathBuf::from("/x/b.md")),
    ];
    assert_eq!(asked(open(&mut d, 1, "/x/b.md")), Some(want));
    assert_eq!(asked(open(&mut d, 1, "a.md")), None, "its tab is there");
}

/// The questions which file each tab holds, and their cancels, in the order of `outs`.
fn questions(outs: Vec<Out>) -> Vec<(bool, Ticket)> {
    let question = |out| match out {
        Out::Do(cmd) => match cmd.task() {
            Some((Task::TabsFiles(1), ticket)) => Some((true, ticket)),
            _ => None,
        },
        Out::TabsCancel {
            task: Task::TabsFiles(1),
            ticket,
        } => Some((false, ticket)),
        _ => None,
    };
    outs.into_iter().filter_map(question).collect()
}

// TICKET-6, TABS-29: a newer question which file each tab holds cancels the older one first.
#[test]
fn a_newer_question_of_the_files_cancels_the_older_one() {
    let mut d = docs();
    open(&mut d, 1, "a.md");
    let first = questions(open(&mut d, 1, "b.md"));
    let [(true, old)] = first[..] else {
        panic!("one question: {first:?}");
    };
    let second = questions(open(&mut d, 1, "c.md"));
    assert!(
        matches!(second[..], [(false, gone), (true, new)] if gone == old && new != old),
        "{second:?}"
    );
}

// TABS-13, TABS-29: the load of the saved tabs asks for no file: the start does not know the
// checkouts of the sessions yet.
#[test]
fn the_load_of_the_tabs_asks_for_no_file() {
    let mut d = docs();
    open(&mut d, 1, "a.md");
    open(&mut d, 1, "b.md");
    let saved = d.tabs_saved();
    let mut d = docs();
    let outs = send(&mut d, Msg::tabs_loaded(saved, Default::default()));
    assert_eq!(paths(&d, 1), ["a.md", "b.md"]);
    assert_eq!(questions(outs), []);
}
