//! The file tree of the library without an app (COMP-4).
use super::*;
use std::path::Path;

// COMP-4, FILES-73: a view that the user picks, or the next one, is the name that the
// state keeps; a key that only moves in the tree is used, another one goes back to the parent.
#[test]
fn the_tree_changes_by_its_messages() {
    let mut f = Files::default();
    assert!(
        matches!(&f.tree_update(Msg::PickView(View::Notes))[..], [Out::View(name)] if *name == View::Notes.name())
    );
    assert!(
        matches!(&f.tree_update(Msg::NextView(Instant::now()))[..], [Out::View(name)] if *name != View::Notes.name())
    );
    assert!(
        f.tree_update(Msg::Key(crate::keys::TreeAct::Down))
            .is_empty(),
        "a move in the tree"
    );
    assert!(matches!(
        &f.tree_update(Msg::Key(crate::keys::TreeAct::Close))[..],
        [Out::Unused]
    ));
    assert!(
        matches!(
            &f.tree_update(Msg::Activate)[..],
            [Out::Picked(Picked::Nothing)]
        ),
        "no row"
    );
}

// COMP-4, FILES-11: the name filter of the tree opens with its key and closes by its message.
#[test]
fn the_name_filter_closes_by_its_message() {
    let mut f = Files::default();
    f.tree_update(Msg::Key(crate::keys::TreeAct::Search));
    assert!(f.tree().find.is_some());
    f.tree_update(Msg::CloseFilter);
    assert!(f.tree().find.is_none());
}

// FILES-93: a new base asks for the scan of the changes against it at once, so that the view reads
// them and shows no list of the old base before the next tick.
#[test]
fn a_new_base_asks_for_its_scan_at_once() {
    let mut f = Files::default();
    f.tree_update(Msg::Scan {
        root: "/r".into(),
        notes: None,
        worktree: Some(".worktrees/1".into()),
        main: false,
    });
    f.tree_update(Msg::PickView(View::WorktreeChanged));
    let out = f.tree_update(Msg::SetBase {
        dir: ".worktrees/1".into(),
        name: "refs/heads/topic".into(),
    });
    let want = crate::docs::tree::Want::Changes {
        worktree: ".worktrees/1".into(),
        base: Some("refs/heads/topic".into()),
    };
    assert!(
        matches!(&out[..], [Out::BaseSet { worktree: true }, Out::Ask(cmd)] if matches!(cmd.as_ref(), crate::core::app::Cmd::ScanTree(scan) if scan.want == want)),
        "{out:?}"
    );
    assert!(f.tree().scanning());
    assert_eq!(f.tree().shown_base(), Some("topic"));
}

/// A repository with two notes in `docs/`, scanned in the text view; an earlier run of the test
/// leaves nothing.
fn repo(name: &str) -> (PathBuf, Files) {
    let root = crate::test_folder::own(std::env::temp_dir().join(format!(
        "zendo-tree-msg-{name}-{}",
        crate::test_folder::tag()
    )));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("docs")).unwrap();
    crate::repo::tests::make_repo(&root);
    std::fs::write(root.join("docs/a.md"), "# A\n").unwrap();
    std::fs::write(root.join("docs/b.md"), "# B\n").unwrap();
    let mut f = Files::default();
    f.set_view(View::Text);
    f.scan_wait(&root, None, None);
    (root, f)
}

// COMP-3, COMP-4, FILES-15, FILES-37, FILES-69: a key that acts on the selected file tells the
// file, so that the parent reads no row of the tree; `n` writes a note only in the Notes view.
#[test]
fn a_key_on_the_selected_file_tells_the_file() {
    let (root, mut f) = repo("keys");
    f.tree_update(Msg::Reveal("docs/a.md".into()));
    let file = |what| crate::core::app::TreeAct::File(Some("docs/a.md".into()), what);
    for (key, what) in [
        (crate::keys::TreeAct::Delete, 'd'),
        (crate::keys::TreeAct::Rename, 'r'),
        (crate::keys::TreeAct::Move, 'm'),
    ] {
        assert!(
            matches!(&f.tree_update(Msg::Key(key))[..], [Out::Act(act)] if format!("{act:?}") == format!("{:?}", file(what))),
            "{key:?}"
        );
    }
    assert!(
        matches!(&f.tree_update(Msg::Key(crate::keys::TreeAct::AddToChat))[..], [Out::Attach(Some(rel))] if rel == Path::new("docs/a.md"))
    );
    assert!(
        f.tree_update(Msg::Key(crate::keys::TreeAct::NewNote))
            .is_empty(),
        "no note outside the Notes view"
    );
    f.tree_update(Msg::PickView(View::Notes));
    assert!(matches!(
        &f.tree_update(Msg::Key(crate::keys::TreeAct::NewNote))[..],
        [Out::NewNote]
    ));
    assert!(
        matches!(
            &f.tree_update(Msg::Key(crate::keys::TreeAct::AddToChat))[..],
            [Out::Attach(None)]
        ),
        "no file selected"
    );
    let _ = std::fs::remove_dir_all(&root);
}

// COMP-4, FILES-86: the button of a move selects the place that it leads to and opens its file;
// the old place of a move is a deleted file, which only shows.
#[test]
fn the_button_of_a_move_selects_its_place_and_opens_it() {
    let (root, mut f) = repo("go-to");
    assert!(
        matches!(&f.tree_update(Msg::GoTo("docs/b.md".into()))[..], [Out::Picked(Picked::File(rel))] if rel == Path::new("docs/b.md"))
    );
    f.tree.deleted.insert("docs/a.md".into());
    assert!(
        f.tree_update(Msg::GoTo("docs/a.md".into())).is_empty(),
        "a deleted file does not open"
    );
    assert_eq!(
        f.tree_file().as_deref(),
        Some(Path::new("docs/a.md")),
        "its row is selected"
    );
    let _ = std::fs::remove_dir_all(&root);
}

// COMP-4, FILES-29, FILES-93, FILES-100: the recap reads the changes of the worktree that a
// worktree view lists, against its chosen base; the tree tells the chosen base of a checkout.
#[test]
fn the_recap_asks_for_the_worktree_of_the_view_with_its_base() {
    let mut f = Files::default();
    let wt = PathBuf::from(".worktrees/1");
    f.tree_update(Msg::Scan {
        root: "/r".into(),
        notes: None,
        worktree: Some(wt.clone()),
        main: false,
    });
    assert!(f.tree_update(Msg::Recap).is_empty(), "no worktree view");
    f.tree_update(Msg::PickView(View::WorktreeChanged));
    assert!(
        matches!(&f.tree_update(Msg::Recap)[..], [Out::Recap { wt: at, base: None, name }] if *at == wt && name == "main")
    );
    assert!(matches!(
        &f.tree_update(Msg::SetBase {
            dir: wt.clone(),
            name: "refs/heads/topic".into()
        })[..],
        [Out::BaseSet { worktree: true }, Out::Ask(_)]
    ));
    assert!(
        matches!(
            &f.tree_update(Msg::SetBase {
                dir: "".into(),
                name: "refs/heads/topic".into()
            })[..],
            [Out::BaseSet { worktree: false }]
        ),
        "the base of the main checkout"
    );
    assert!(
        matches!(&f.tree_update(Msg::Recap)[..], [Out::Recap { base: Some(base), name, .. }] if base == "refs/heads/topic" && name == "topic")
    );
    assert!(
        matches!(&f.tree_update(Msg::BaseOf(wt))[..], [Out::BaseOf(Some(base))] if base == "refs/heads/topic")
    );
    assert!(matches!(
        &f.tree_update(Msg::BaseOf(".worktrees/2".into()))[..],
        [Out::BaseOf(None)]
    ));
}

// COMP-4, FILES-87: the tree gives the moves of zendo for the state; a tree that was never filled
// is stale until its scan comes.
#[test]
fn the_tree_tells_its_moves_and_whether_it_is_stale() {
    let mut f = Files::default();
    let moves = vec![(PathBuf::from("docs/a.md"), PathBuf::from("docs/c.md"))];
    f.tree_update(Msg::OwnMoves(moves.clone()));
    assert!(matches!(&f.tree_update(Msg::Moves)[..], [Out::Moves(now)] if *now == moves));
    assert!(matches!(&f.tree_update(Msg::Stale)[..], [Out::Stale]));
    let (root, mut f) = repo("stale");
    assert!(f.tree_update(Msg::Stale).is_empty(), "a filled tree");
    let _ = std::fs::remove_dir_all(&root);
}

// VIEW-1, COMP-2, FILES-11, FILES-74, FILES-82: the view gives what the screen draws as data: the rows, the
// selection and its file, the view, the name filter, the hint of the strip.
#[test]
fn the_view_gives_what_the_screen_draws() {
    let (root, mut f) = repo("view");
    f.tree_update(Msg::Reveal("docs/b.md".into()));
    let view = f.tree_view();
    assert_eq!(
        (view.view, view.file.as_deref()),
        (View::Text, Some(Path::new("docs/b.md")))
    );
    assert_eq!(
        view.rows.get(view.sel).map(|r| r.rel.clone()),
        Some(PathBuf::from("docs/b.md"))
    );
    assert!(view.filter.is_none() && view.hint_until.is_none() && !view.stale);
    assert!(
        view.extensions
            && !view.worktree_view
            && view.changes_shown.is_none()
            && view.project.is_none(),
        "the text view"
    );
    assert!(
        !view.views.iter().any(|(v, _)| v.is_worktree()),
        "no worktree views"
    );
    f.set_main_checkout(true);
    assert!(
        f.tree_view().views.contains(&(View::Worktree, false)),
        "the main checkout has no worktree view (FILES-82)"
    );
    let now = Instant::now();
    f.tree_update(Msg::NextView(now));
    f.tree_update(Msg::Key(crate::keys::TreeAct::Search));
    let view = f.tree_view();
    assert!(view.filter.is_some_and(|q| q.is_empty()) && view.hint_until.is_some_and(|t| t > now));
    let _ = std::fs::remove_dir_all(&root);
}
