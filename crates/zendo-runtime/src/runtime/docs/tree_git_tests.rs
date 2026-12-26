//! The changes of a worktree as git tells them (FILES-83, FILES-87): the read of its output. The
//! tests that run `git` are in the root `tests/tree_worktrees/tree_git.rs` (ADR 0049).
use super::{Change, ChangeKind, Link, parse, with_new};

fn kinds(changes: &[Change]) -> Vec<(String, ChangeKind)> {
    changes
        .iter()
        .map(|c| (c.rel.display().to_string(), c.kind.clone()))
        .collect()
}

// FILES-111, FILES-114, FILES-115: a changed submodule gives the commit that the base records,
// a new one none, and a deleted one no link.
#[test]
fn a_submodule_of_the_diff_gives_its_recorded_commit() {
    let (found, links) = parse(
        ":160000 160000 aaa 000 M\0lib\0:000000 160000 000 bbb A\0new\0:160000 000000 ccc 000 D\0gone\0",
    );
    assert_eq!(
        kinds(&found),
        [
            ("lib".into(), ChangeKind::Modified),
            ("new".into(), ChangeKind::Added),
            ("gone".into(), ChangeKind::Deleted)
        ]
    );
    assert_eq!(
        links,
        [
            Link {
                rel: "lib".into(),
                base: Some("aaa".into())
            },
            Link {
                rel: "new".into(),
                base: None
            }
        ]
    );
}

// FILES-87: with `-z` each path comes as it is, also with a quote or a tab in it, and a move gives
// its two places (the review of W1, W1-7).
#[test]
fn the_output_of_git_gives_each_path_as_it_is() {
    let line = |status: &str| format!(":100644 100644 {0} {0} {status}", "0".repeat(40));
    let out = [
        "R100",
        "\0q\"q.md\0r\tr.md\0",
        "M",
        "\0a b.md\0",
        "D",
        "\0gone.md\0",
        "C90",
        "\0src.md\0copy.md\0",
        "A",
        "\0new.md\0",
    ]
    .chunks(2)
    .map(|p| line(p[0]) + p[1])
    .collect::<String>();
    let (found, links) = parse(&out);
    assert!(links.is_empty(), "FILES-111: no submodule");
    assert_eq!(
        kinds(&found),
        [
            ("q\"q.md".into(), ChangeKind::MovedTo("r\tr.md".into())),
            ("r\tr.md".into(), ChangeKind::MovedFrom("q\"q.md".into())),
            ("a b.md".into(), ChangeKind::Modified),
            ("gone.md".into(), ChangeKind::Deleted),
            ("copy.md".into(), ChangeKind::Added),
            ("new.md".into(), ChangeKind::Added),
        ]
    );
}

// FILES-83, FILES-87: a new file at the old place of a move is a new file, and the move is a deleted
// and a new file then (the review of W1, W1-6).
#[test]
fn a_new_file_at_the_old_place_of_a_move_is_new() {
    let (moved, _) = parse(":100644 100644 a b R100\0k.md\0k2.md\0");
    let found = with_new(moved, vec!["k.md".into(), "x.md".into()]);
    assert_eq!(
        kinds(&found),
        [
            ("k.md".into(), ChangeKind::Added),
            ("k2.md".into(), ChangeKind::Added),
            ("x.md".into(), ChangeKind::Added)
        ]
    );
}
