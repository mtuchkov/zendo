//! The file tree of the library without an app (COMP-4).
use super::*;

// COMP-4, FILES-73: a view that the user picks, or the next one, is the name that the
// state keeps; a key that only moves in the tree is used, another one goes back to the parent.
#[test]
fn the_tree_changes_by_its_messages() {
    let mut f = Files::default();
    assert!(matches!(&f.tree_update(Msg::PickView(View::Notes))[..], [Out::View(name)] if *name == View::Notes.name()));
    assert!(matches!(&f.tree_update(Msg::NextView(Instant::now()))[..], [Out::View(name)] if *name != View::Notes.name()));
    assert!(f.tree_update(Msg::Key(crate::keys::TreeAct::Down)).is_empty(), "a move in the tree");
    assert!(matches!(&f.tree_update(Msg::Key(crate::keys::TreeAct::Close))[..], [Out::Unused]));
    assert!(matches!(&f.tree_update(Msg::Activate)[..], [Out::Picked(Picked::Nothing)]), "no row");
}

// COMP-4, FILES-11: the name filter of the tree opens with its key and closes by its message.
#[test]
fn the_name_filter_closes_by_its_message() {
    let mut f = Files::default();
    f.tree_update(Msg::Key(crate::keys::TreeAct::Search));
    assert!(f.filtering());
    f.tree_update(Msg::CloseFilter);
    assert!(!f.filtering());
}

// FILES-93: a new base asks for the scan of the changes against it at once, so that the view reads
// them and shows no list of the old base before the next tick.
#[test]
fn a_new_base_asks_for_its_scan_at_once() {
    let mut f = Files::default();
    f.tree_update(Msg::Scan { root: "/r".into(), notes: None, worktree: Some(".worktrees/1".into()), main: false });
    f.tree_update(Msg::PickView(View::WorktreeChanged));
    let out = f.tree_update(Msg::SetBase { dir: ".worktrees/1".into(), name: "refs/heads/topic".into() });
    let want = crate::docs::tree::Want::Changes { worktree: ".worktrees/1".into(), base: Some("refs/heads/topic".into()) };
    assert!(matches!(&out[..], [Out::BaseSet, Out::Ask(cmd)] if matches!(cmd.as_ref(), crate::core::app::Cmd::ScanTree(scan) if scan.want == want)), "{out:?}");
    assert!(f.tree().scanning());
    assert_eq!(f.tree().shown_base(), Some("topic"));
}
