use super::{in_worktree, split};

// FILES-34: the top line shows the path in the worktree; the head of the note names the worktree.
#[test]
fn a_worktree_path_names_its_worktree() {
    assert_eq!(in_worktree(".worktrees/3/src/main.rs"), "src/main.rs");
    assert_eq!(
        in_worktree("docs/zendo/files/files.md"),
        "docs/zendo/files/files.md"
    );
    assert_eq!(
        split(".worktrees/12/a/b.md"),
        Some((".worktrees/12", "a/b.md"))
    );
    assert_eq!(split(".worktrees/12"), None);
}
