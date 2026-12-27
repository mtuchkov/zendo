use super::{doc_rel, in_worktree, split};
use std::path::Path;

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

// FILES-38, FILES-48: the path of a file of the repository without its worktree, in its lexical
// form; none outside the repository.
#[test]
fn the_path_of_a_document_has_no_worktree_and_no_dots() {
    let root = Path::new("/r");
    let doc = |p: &str| doc_rel(root, Path::new(p));
    assert_eq!(
        doc("/r/.worktrees/1/docs/a.md").as_deref(),
        Some("docs/a.md")
    );
    assert_eq!(doc("/r/docs/../code.rs").as_deref(), Some("code.rs"));
    assert_eq!(doc("/r/../x.md"), None);
    assert_eq!(doc("/s/a.md"), None);
}
