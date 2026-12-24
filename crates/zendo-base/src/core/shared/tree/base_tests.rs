//! The base of the worktree changed view that the tree keeps (FILES-93, FILES-96, FILES-97). Git
//! for the base is tested in `runtime::docs::tree_git_base`.
use super::{Path, Tree};
use crate::core::shared::tree;
use std::path::PathBuf;

// FILES-93, FILES-96, FILES-97: the tree keeps the chosen base of each checkout; without one, the
// head names the base of the last answer of git.
#[test]
fn the_tree_keeps_a_base_for_each_checkout() {
    let mut t = Tree::default();
    assert_eq!(t.base_of(Path::new(".worktrees/1")), None);
    t.set_base(PathBuf::from(".worktrees/1"), "refs/heads/topic".into());
    assert_eq!(
        t.base_of(Path::new(".worktrees/1")),
        Some("refs/heads/topic")
    );
    assert_eq!(
        t.base_name(Path::new(".worktrees/1")),
        Some("topic"),
        "the head names the branch"
    );
    assert_eq!(
        t.base_of(Path::new("")),
        None,
        "the main checkout keeps its own"
    );
    t.drop_changes();
    assert_eq!(
        t.base_of(Path::new(".worktrees/1")),
        Some("refs/heads/topic"),
        "a new view keeps the choice"
    );
}

// FILES-93: a new base of a checkout that the view does not show keeps the rows that show; a new
// base of the checkout that shows lists its changes again.
#[test]
fn a_new_base_of_another_checkout_keeps_the_rows() {
    let mut t = Tree {
        view: tree::View::WorktreeChanged,
        worktree: Some(".worktrees/1".into()),
        ..Tree::default()
    };
    t.listing.set(vec![".worktrees/1/a.md".into()], Vec::new());
    assert_eq!(
        t.set_base(".worktrees/2".into(), "refs/heads/topic".into()),
        Some(false),
        "not the checkout that shows"
    );
    assert_eq!(t.files(), [PathBuf::from(".worktrees/1/a.md")]);
    assert_eq!(
        t.base_of(Path::new(".worktrees/2")),
        Some("refs/heads/topic")
    );
    assert_eq!(
        t.set_base(".worktrees/1".into(), "refs/heads/topic".into()),
        Some(true)
    );
    assert!(t.files().is_empty(), "the rows of the old base go");
    assert_eq!(
        t.set_base(".worktrees/1".into(), "refs/heads/topic".into()),
        None,
        "the base already"
    );
}
