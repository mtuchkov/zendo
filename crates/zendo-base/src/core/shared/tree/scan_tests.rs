//! Which answers of a scan the tree takes (TICKET-1, FILES-93, FILES-147).
use super::{Scan, Want};
use crate::core::shared::tree::{Tree, View};
use std::path::{Path, PathBuf};

/// A tree of the repository `/r` in the worktree changed view of `.worktrees/1`, whose scan runs:
/// the scan.
fn changed_view() -> (Tree, Scan) {
    let mut t = Tree {
        view: View::WorktreeChanged,
        worktree: Some(PathBuf::from(".worktrees/1")),
        ..Tree::default()
    };
    let scan = t.scan(Path::new("/r")).expect("the scan of the changes");
    (t, scan)
}

// TICKET-1, FILES-93: the tree takes the answer of the scan that it waits for, and a later result
// of the same scan; not the answer of another scan, nor one for a base or a view that it shows no
// more.
#[test]
fn the_tree_takes_only_the_answer_of_the_scan_that_it_shows() {
    let (mut t, scan) = changed_view();
    assert!(t.takes(&scan), "the scan that it waits for");
    let other = Scan {
        want: Want::Changes {
            worktree: ".worktrees/1".into(),
            base: Some("refs/heads/topic".into()),
        },
        ..scan.clone()
    };
    assert!(!t.takes(&other), "another scan");
    t.set_base(PathBuf::from(".worktrees/1"), "refs/heads/topic".into());
    assert!(!t.takes(&scan), "another base is chosen");
    let (mut t, scan) = changed_view();
    t.view = View::Text;
    assert!(!t.takes(&scan), "another view");
}
