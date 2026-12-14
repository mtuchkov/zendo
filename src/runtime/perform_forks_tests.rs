use super::{Ask, Msg, Path, PathBuf, Told, perform, resolved, uncommitted};
use crate::core::{agent, side_chats};
use std::{env, fs as std_fs, process};
use std::os::unix::fs as unix_fs;

/// A folder of its own for each test, empty at its start.
fn dir(name: &str) -> PathBuf {
    let d = env::temp_dir().join(format!("zendo-perform-forks-{name}-{}", process::id()));
    let _ = std_fs::remove_dir_all(&d);
    std_fs::create_dir_all(&d).unwrap();
    d
}

// FORK-10: a path that leaves the worktree through `..` or a link is outside it.
#[test]
fn a_path_resolves_dots_and_links() {
    let d = dir("resolved");
    let tree = d.join(".worktrees/0-1");
    std_fs::create_dir_all(tree.join("src")).unwrap();
    std_fs::create_dir_all(d.join("src")).unwrap();
    unix_fs::symlink(d.join("src"), tree.join("out")).unwrap();
    let inside = |p: &Path| resolved(p).is_some_and(|r| r.starts_with(resolved(&tree).unwrap()));
    assert!(inside(&tree.join("src/new.rs")), "a new file in the worktree");
    assert!(!inside(&tree.join("../../src/x.rs")), "out through ..");
    assert!(!inside(&tree.join("out/x.rs")), "out through a link");
    assert!(!inside(&tree.join("out/../x.rs")), "a link, then .., goes where the link goes");
    assert!(inside(&tree.join("src/../src/x.rs")));
    unix_fs::symlink(d.join("nowhere/x.rs"), tree.join("dangling")).unwrap();
    assert!(!inside(&tree.join("dangling")), "a link that leads nowhere could make a file anywhere");
    assert!(!inside(&tree.join("dangling/x.rs")), "also a path through it");
    let _ = std_fs::remove_dir_all(&d);
}

// FORK-7, COMP-6: the number of a new fork is the first one from the next number up whose worktree
// is not there; the answer goes to the side chats in the message of the agent group, with the
// ticket of the question.
#[test]
fn a_fork_number_skips_the_worktrees_that_are_there() {
    let d = dir("number");
    std_fs::create_dir_all(d.join(".worktrees/2-1")).unwrap();
    let told = perform(Ask::Number { parent: 2, start: 1, ticket: 9 }, &d);
    let number = |m: &Msg| matches!(m, Msg::AgentGroup(agent::Msg::Sides(side_chats::Msg::Told(Told::Number { n: Some(2), ticket: 9 }))));
    assert!(matches!(told.as_slice(), [m] if number(m)), "{told:?}");
    let _ = std_fs::remove_dir_all(&d);
}

// FORK-19, HISTORY-12: a folder that is no checkout of its own has no changes of its own.
#[test]
fn a_folder_without_git_has_no_changes() {
    let d = dir("dirty");
    std_fs::write(d.join("a.md"), "a").unwrap();
    assert!(!uncommitted(&d));
    let _ = std_fs::remove_dir_all(&d);
}
