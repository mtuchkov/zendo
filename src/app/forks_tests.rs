use super::*;

// FORK-10: a path that leaves the worktree through `..` or a link is outside it.
#[test]
fn a_path_resolves_dots_and_links() {
    let d = std::env::temp_dir().join(format!("zendo-forks-resolved-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    let tree = d.join(".worktrees/0-1");
    std::fs::create_dir_all(tree.join("src")).unwrap();
    std::fs::create_dir_all(d.join("src")).unwrap();
    std::os::unix::fs::symlink(d.join("src"), tree.join("out")).unwrap();
    let inside = |p: &Path| resolved(p).starts_with(resolved(&tree));
    assert!(inside(&tree.join("src/new.rs")), "a new file in the worktree");
    assert!(!inside(&tree.join("../../src/x.rs")), "out through ..");
    assert!(!inside(&tree.join("out/x.rs")), "out through a link");
    assert!(!inside(&tree.join("out/../x.rs")), "a link, then .., goes where the link goes");
    assert!(inside(&tree.join("src/../src/x.rs")));
    let _ = std::fs::remove_dir_all(&d);
}
