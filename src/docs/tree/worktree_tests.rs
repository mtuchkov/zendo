//! The changes of a worktree as git tells them (FILES-83, FILES-87).
use super::*;

fn kinds(changes: &[Change]) -> Vec<(String, ChangeKind)> {
    changes.iter().map(|c| (c.rel.display().to_string(), c.kind.clone())).collect()
}

// FILES-87: with `-z` each path comes as it is, also with a quote or a tab in it, and a move gives
// its two places (the review of W1, W1-7).
#[test]
fn the_output_of_git_gives_each_path_as_it_is() {
    let found = parse("R100\0q\"q.md\0r\tr.md\0M\0a b.md\0D\0gone.md\0C90\0src.md\0copy.md\0A\0new.md\0");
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
    let found = with_new(parse("R100\0k.md\0k2.md\0"), vec!["k.md".into(), "x.md".into()]);
    assert_eq!(kinds(&found), [("k.md".into(), ChangeKind::Added), ("k2.md".into(), ChangeKind::Added), ("x.md".into(), ChangeKind::Added)]);
}
