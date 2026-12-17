use super::{Kind, Path, PathBuf, Rc, Row, Tree, View};
use std::slice;

// A change of the tree, with what it changes.
type Change = (&'static str, fn(&mut Tree));

// FILES-4, FILES-31: the two worktree views come after text, and only while the session has a
// worktree; the notes view comes last.
#[test]
fn the_worktree_views_follow_text_only_with_a_worktree() {
    let mut t = Tree {
        view: View::Text,
        ..Default::default()
    };
    t.next_view();
    assert_eq!(
        t.view,
        View::Notes,
        "no worktree: v skips both worktree views"
    );
    t.view = View::Text;
    t.worktree = Some(PathBuf::from(".worktrees/1"));
    t.next_view();
    assert_eq!(t.view, View::Worktree);
    t.next_view();
    assert_eq!(t.view, View::WorktreeChanged);
    t.next_view();
    assert_eq!(t.view, View::Notes);
    t.next_view();
    assert_eq!(t.view, View::Docs);
    for v in [View::Worktree, View::WorktreeChanged, View::Notes] {
        assert_eq!(
            View::from_name(v.name()),
            Some(v),
            "the view is kept by its name (FILES-10)"
        );
    }
}

// FILES-87: a file that zendo moved twice pairs its first and its last place; a move back to the
// first place is no move (the review of W1, W1-2).
#[test]
fn the_moves_of_zendo_follow_a_file() {
    let mut t = Tree::default();
    let p = |s: &str| PathBuf::from(s);
    t.moved_here(p("b.md"), p("c.md"));
    t.moved_here(p("c.md"), p("d.md"));
    assert_eq!(t.own_moves(), [(p("b.md"), p("d.md"))]);
    t.moved_here(p("d.md"), p("b.md"));
    assert!(t.own_moves().is_empty(), "back at its first place");
}

// FILES-87: a move of zendo goes from the state when git no longer lists its places; not on an error
// of git, not in the view of the main checkout for a worktree, and not on the first answer after the
// move (the review of W1, W1-10).
#[test]
fn a_move_of_zendo_goes_only_when_git_no_longer_lists_it() {
    let p = |s: &str| PathBuf::from(s);
    let (wt, mv) = (
        p(".worktrees/1"),
        (p(".worktrees/1/b.md"), p(".worktrees/1/c.md")),
    );
    let mut t = Tree::default();
    t.moved_here(mv.0.clone(), mv.1.clone());
    t.take_changes(wt.clone(), Ok(Vec::new()));
    assert_eq!(
        t.own_moves(),
        slice::from_ref(&mv),
        "a scan that started before the move"
    );
    t.take_changes(wt.clone(), Err("git failed".into()));
    assert_eq!(t.own_moves(), slice::from_ref(&mv), "an error of git");
    t.take_changes(p(""), Ok(Vec::new()));
    assert_eq!(
        t.own_moves(),
        slice::from_ref(&mv),
        "the main checkout does not list the worktrees"
    );
    t.take_changes(wt.clone(), Ok(Vec::new()));
    assert!(t.own_moves().is_empty(), "git lists neither place");
    // The answers for worktree 1 leave the moves of the main checkout and of worktree 2.
    let (main, other) = (
        (p("docs/a.md"), p("docs/b.md")),
        (p(".worktrees/2/x.md"), p(".worktrees/2/y.md")),
    );
    t.set_own_moves(vec![main.clone(), other.clone(), mv]);
    t.take_changes(wt.clone(), Ok(Vec::new()));
    t.take_changes(wt, Ok(Vec::new()));
    assert_eq!(
        t.own_moves(),
        [main, other],
        "the moves of other folders stay"
    );
}

// FILES-87: a move stays fresh until an answer for its own folder: an answer for the main checkout
// or for another worktree does not count (the review of W1, W1-10).
#[test]
fn a_move_stays_fresh_until_an_answer_for_its_folder() {
    let p = |s: &str| PathBuf::from(s);
    let (wt, mv) = (
        p(".worktrees/1"),
        (p(".worktrees/1/b.md"), p(".worktrees/1/c.md")),
    );
    let mut t = Tree::default();
    t.moved_here(mv.0.clone(), mv.1.clone());
    t.take_changes(p(""), Ok(Vec::new()));
    t.take_changes(p(".worktrees/2"), Ok(Vec::new()));
    t.take_changes(wt.clone(), Ok(Vec::new()));
    assert_eq!(
        t.own_moves(),
        slice::from_ref(&mv),
        "the first answer for its folder keeps it"
    );
    t.take_changes(wt, Ok(Vec::new()));
    assert!(t.own_moves().is_empty(), "the next one does not");
}

// BUDGET-1, MODEL-3: the frames share the rows that `update` made while nothing that they are made
// of changes.
#[test]
fn the_rows_stay_while_nothing_changes() {
    let mut t = Tree {
        view: View::Text,
        ..Default::default()
    };
    t.listing
        .set(vec!["a/b.rs".into(), "c.md".into()], vec!["a".into()]);
    t.settle();
    let first = t.rows();
    assert!(Rc::ptr_eq(&first, &t.rows()), "the same rows");
    t.expand_all();
    t.settle();
    let open = t.rows();
    assert!(
        !Rc::ptr_eq(&first, &open) && open.len() == 3,
        "all folders open: {open:?}"
    );
    assert!(Rc::ptr_eq(&open, &t.rows()), "the same rows again");
}

// BUDGET-1, FILES-4, FILES-5, FILES-11, FILES-25, FILES-26, FILES-67: after a change of each
// thing that the rows are made of, the rows are the ones that a new make gives.
#[test]
fn each_change_shows_in_the_rows() {
    let mut t = Tree {
        view: View::Text,
        ..Default::default()
    };
    let same =
        |t: &Tree, what: &str| assert_eq!(*t.rows(), *t.make_rows(), "after a change of {what}");
    let changes: [Change; 17] = [
        ("the files", |t| {
            t.listing.set(
                vec!["docs/a.md".into(), "wt/x.md".into(), "b.rs".into()],
                vec!["docs".into(), "wt".into()],
            )
        }),
        ("the open folders", |t| _ = t.opened.insert("docs".into())),
        ("the filter", |t| t.find = Some("b".into())),
        ("the [.*] of the filter", |t| t.find_regex = true),
        ("the end of the filter", |t| t.find = None),
        ("the structure", |t| {
            t.structure = Some(toml::from_str("[[entry]]\npath = \"docs\"\nmain = true\n").unwrap())
        }),
        ("the view", |t| t.view = View::Structure),
        ("the named files", |t| {
            _ = t.named_files.insert("docs".into())
        }),
        ("the notes folder", |t| t.notes = Some("/n".into())),
        ("the open notes folder", |t| {
            _ = t.opened.insert("/n".into())
        }),
        ("the notes files", |t| t.notes_files = vec!["x.md".into()]),
        ("the worktree view", |t| t.view = View::Worktree),
        ("the worktree", |t| t.worktree = Some("wt".into())),
        ("the changed view", |t| {
            (t.view, t.worktree) = (View::WorktreeChanged, None)
        }),
        ("the main checkout", |t| t.main_checkout = true),
        ("the notes view", |t| t.view = View::Notes),
        ("the rows of the notes view", |t| {
            t.notes_view = vec![Row {
                rel: "n.md".into(),
                name: "n".into(),
                depth: 0,
                kind: Kind::File,
                section: false,
            }]
        }),
    ];
    for (what, change) in changes {
        t.settle();
        change(&mut t);
        same(&t, what);
        t.settle();
        same(&t, what);
    }
}

// BUDGET-1: the structure view without main materials shows the docs tree: it needs the tree of
// the files and the folders.
#[test]
fn a_structure_without_main_materials_needs_the_full_tree() {
    let t = Tree {
        view: View::Structure,
        structure: Some(toml::from_str("[[entry]]\npath = \"docs\"\n").unwrap()),
        ..Default::default()
    };
    assert!(t.need().full && !t.need().bare);
    let t = Tree {
        view: View::Structure,
        structure: Some(toml::from_str("[[entry]]\npath = \"docs\"\nmain = true\n").unwrap()),
        ..Default::default()
    };
    assert!(t.need().bare && !t.need().full);
}

// BUDGET-1: a reveal of a file whose folders are open already makes no new rows.
#[test]
fn a_reveal_in_open_folders_keeps_the_rows() {
    let mut t = Tree {
        view: View::Text,
        ..Default::default()
    };
    t.listing.set(
        vec!["a/b.rs".into(), "a/c/d.rs".into()],
        vec!["a".into(), "a/c".into()],
    );
    t.expand_all();
    t.settle();
    let open = t.rows();
    t.reveal(Path::new("a/c/d.rs"));
    t.settle();
    assert!(Rc::ptr_eq(&open, &t.rows()), "the same rows");
    t.toggle(Path::new("a/c"));
    t.settle();
    assert!(
        !Rc::ptr_eq(&open, &t.rows()),
        "a closed folder makes new rows"
    );
}
