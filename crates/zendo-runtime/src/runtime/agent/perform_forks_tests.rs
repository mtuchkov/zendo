use super::{Ask, Path, PathBuf, Told, codex, perform, resolved, uncommitted};
use crate::core::machine::codex_trust;
use std::os::unix::fs as unix_fs;
use std::{env, fs as std_fs, process};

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
    assert!(
        inside(&tree.join("src/new.rs")),
        "a new file in the worktree"
    );
    assert!(!inside(&tree.join("../../src/x.rs")), "out through ..");
    assert!(!inside(&tree.join("out/x.rs")), "out through a link");
    assert!(
        !inside(&tree.join("out/../x.rs")),
        "a link, then .., goes where the link goes"
    );
    assert!(inside(&tree.join("src/../src/x.rs")));
    unix_fs::symlink(d.join("nowhere/x.rs"), tree.join("dangling")).unwrap();
    assert!(
        !inside(&tree.join("dangling")),
        "a link that leads nowhere could make a file anywhere"
    );
    assert!(
        !inside(&tree.join("dangling/x.rs")),
        "also a path through it"
    );
    let _ = std_fs::remove_dir_all(&d);
}

// FORK-7, COMP-6, ADR 0043: the number of a new fork is the first one from the next number up whose
// worktree is not there; the answer is the answer of the side chats, with the ticket of the
// question, and no wrap of the agent group.
#[test]
fn a_fork_number_skips_the_worktrees_that_are_there() {
    let d = dir("number");
    std_fs::create_dir_all(d.join(".worktrees/2-1")).unwrap();
    let told = perform(
        Ask::Number {
            parent: 2,
            start: 1,
            ticket: 9,
        },
        &d,
    );
    assert!(
        matches!(
            told,
            Told::Number {
                n: Some(2),
                ticket: 9
            }
        ),
        "{told:?}"
    );
    let _ = std_fs::remove_dir_all(&d);
}

// CMD-31, CMD-32, COMP-6, ADR 0043: a machine with no Codex home has no question about Codex, in
// the answer of the questions; an answer of the user tells nothing back.
#[test]
fn a_question_about_codex_answers_the_questions_only() {
    let d = dir("codex");
    let check = codex_trust::Cmd::Check {
        config: d.join("no-home/config.toml"),
        answers: None,
        needs_home: true,
    };
    assert!(matches!(
        codex(check, &d.join("locks")),
        Some(codex_trust::Told::NoCodex)
    ));
    let answered = codex_trust::Cmd::Answered {
        answers: d.join("answers.toml"),
        question: codex_trust::Question::Trust,
        state: "s".into(),
        no: false,
    };
    assert!(
        codex(answered, &d.join("locks")).is_none(),
        "an answer of the user tells nothing"
    );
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

// ADR 0043, COMP-6: the questions of the side chats and about Codex answer their owner only.
const _: fn(Ask, &Path) -> Told = perform;
const _: fn(codex_trust::Cmd, &Path) -> Option<codex_trust::Told> = codex;
