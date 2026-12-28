//! The commands of a backup that waits, on real files, each test in a folder of its own.
use crate::core::shared::backup_io;
use crate::core::shared::writes_io;
use std::path::{Path, PathBuf};

use crate::atomic;
use crate::core::app;
use crate::core::app::{BaseHash, Cmd, Msg};
use crate::core::shared::backup::{Found, Side, Version, Versions};
use crate::core::shared::backup_io::Cmd as BackupCmd;
use crate::runtime::docs::perform_files::write_note;
use crate::runtime::perform::{Context, perform};
use std::fs;
use zendo_test_support::test_folder;

/// The file `a.md` with "outside\n" in a clean folder of the test `name`, and the context of its
/// commands, with its lock files beside the folder.
fn file(name: &str) -> (PathBuf, Context) {
    let top = test_folder::temp(&format!("zendo-backup-cmd-{name}"));
    let _ = fs::remove_dir_all(&top);
    fs::create_dir_all(top.join("files")).unwrap();
    let mut context = Context::new(top.join("files"));
    context.locks = top.join("locks");
    let path = top.join("files/a.md");
    fs::write(&path, "outside\n").unwrap();
    (path, context)
}

fn backup(path: &Path) -> PathBuf {
    atomic::backup_of(path)
}

fn found(context: &Context, r: BackupCmd) -> Found {
    let path = r
        .path()
        .cloned()
        .expect("a command of a backup names its file");
    match super::reconcile(context, r) {
        backup_io::News::Found { path: told, found } if told == path => found,
        other => panic!("not the answer of a backup: {other:?}"),
    }
}

fn text(t: &str) -> Version {
    Version::Text(t.to_string())
}

// WRITE-19: the text of zendo goes into `name~~`, the file keeps the version from outside, and the
// answer tells both.
#[test]
fn the_keep_tells_both_versions() {
    let (path, context) = file("keep");
    let told = found(
        &context,
        BackupCmd::Keep {
            path: path.clone(),
            text: "zendo\n".into(),
        },
    );
    assert_eq!(
        told,
        Found::Both(Versions {
            file: text("outside\n"),
            backup: text("zendo\n")
        })
    );
    assert_eq!(fs::read_to_string(backup(&path)).unwrap(), "zendo\n");
}

// WRITE-23: a look tells the two files, or that no backup is there.
#[test]
fn the_look_tells_the_versions() {
    let (path, context) = file("look");
    assert_eq!(
        found(&context, BackupCmd::Look { path: path.clone() }),
        Found::None
    );
    fs::write(backup(&path), b"\xff\xfe").unwrap();
    let told = found(&context, BackupCmd::Look { path: path.clone() });
    assert_eq!(
        told,
        Found::Both(Versions {
            file: text("outside\n"),
            backup: Version::Bytes(BaseHash::of_bytes(b"\xff\xfe"))
        })
    );
}

// WRITE-23, WRITE-17: the backup of a write of a second zendo is not one that waits.
#[test]
fn the_look_of_a_file_that_a_second_zendo_writes_is_busy() {
    let (path, context) = file("look-busy");
    let _held = atomic::lock(&context.locks, &path).unwrap();
    fs::write(backup(&path), "before\n").unwrap();
    assert_eq!(found(&context, BackupCmd::Look { path }), Found::Busy);
}

// WRITE-29: the choice goes to the disk while the two files hold what the question showed.
#[test]
fn the_choice_of_each_side_goes_to_the_disk() {
    let (path, context) = file("choose");
    let choose = |keep| BackupCmd::Choose {
        path: path.clone(),
        keep,
        file: Some(BaseHash::of("outside\n")),
        backup: Some(BaseHash::of("zendo\n")),
    };
    fs::write(backup(&path), "zendo\n").unwrap();
    assert_eq!(
        found(&context, choose(Side::Backup)),
        Found::Chosen(Side::Backup)
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), "zendo\n");
    assert!(!backup(&path).exists());
    fs::write(&path, "outside\n").unwrap();
    fs::write(backup(&path), "zendo\n").unwrap();
    assert_eq!(
        found(&context, choose(Side::File)),
        Found::Chosen(Side::File)
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), "outside\n");
    assert!(!backup(&path).exists());
}

// WRITE-29: a file that changed after the question changes neither file, and the answer tells the
// two files again.
#[test]
fn a_choice_over_a_changed_file_changes_nothing() {
    let (path, context) = file("choose-changed");
    fs::write(backup(&path), "zendo\n").unwrap();
    fs::write(&path, "again\n").unwrap();
    let choose = BackupCmd::Choose {
        path: path.clone(),
        keep: Side::Backup,
        file: Some(BaseHash::of("outside\n")),
        backup: Some(BaseHash::of("zendo\n")),
    };
    assert_eq!(
        found(&context, choose),
        Found::Both(Versions {
            file: text("again\n"),
            backup: text("zendo\n")
        })
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), "again\n");
    assert_eq!(fs::read_to_string(backup(&path)).unwrap(), "zendo\n");
}

// WRITE-26, COMP-6: a write of a file whose backup waits writes nothing, and tells the writes
// that the backup waits: it does not fail. The backups look at the two files themselves.
#[test]
fn a_write_over_a_backup_that_waits_tells_the_writes() {
    let (path, context) = file("write-waits");
    fs::write(backup(&path), "zendo\n").unwrap();
    let answers = write_new(&context, &path);
    assert!(
        matches!(&answers[..], [writes_io::News::Waits { path: p }] if *p == path),
        "{answers:?}"
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), "outside\n");
    assert_eq!(fs::read_to_string(backup(&path)).unwrap(), "zendo\n");
}

// WRITE-26: a backup that waits and that zendo cannot read still stops the write: the file
// keeps what it holds, and the writes hear that the backup waits.
#[test]
fn a_write_over_an_unreadable_backup_that_waits_waits_too() {
    use std::os::unix::fs::PermissionsExt;
    let (path, context) = file("write-waits-unreadable");
    fs::write(backup(&path), "zendo\n").unwrap();
    fs::set_permissions(backup(&path), fs::Permissions::from_mode(0o000)).unwrap();
    let answers = write_new(&context, &path);
    fs::set_permissions(backup(&path), fs::Permissions::from_mode(0o644)).unwrap();
    assert!(
        matches!(&answers[..], [writes_io::News::Waits { path: p }] if *p == path),
        "{answers:?}"
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), "outside\n");
    assert_eq!(fs::read_to_string(backup(&path)).unwrap(), "zendo\n");
}

/// The answers of the writes to a write of "new\n" over `path` with the base "outside\n".
fn write_new(context: &Context, path: &Path) -> Vec<writes_io::News> {
    let write = writes_io::Cmd::Write {
        path: path.to_path_buf(),
        body: "new\n".into(),
        base: Some(BaseHash::of("outside\n")),
        queued: false,
        new: false,
    };
    write_note(context, write)
}

/// The answers of a file operation `op`.
fn file_op(context: &Context, op: app::FileOp) -> Vec<Msg> {
    perform(Cmd::File(op), context)
}

// WRITE-26, WRITE-23, FAIL-7 (S73-1), COMP-6: a move or a delete of a file whose backup waits
// changes neither file: the one answer is the refusal, which names the backup, the step and the
// path whose backup waits; the core asks for the look itself.
#[test]
fn a_move_or_a_delete_waits_for_the_backup() {
    use crate::core::app::{FileOp, Refusal};
    let (path, context) = file("move-delete");
    fs::write(backup(&path), "before\n").unwrap();
    let target = path.with_file_name("b.md");
    for op in [
        FileOp::Delete {
            path: path.clone(),
            trash: None,
        },
        FileOp::Move {
            old: path.clone(),
            target: target.clone(),
            done: Some("renamed"),
        },
    ] {
        let answers = file_op(&context, op);
        assert!(
            matches!(&answers[..], [Msg::FileDone { result: Err(Refusal::Waits { path: p, why }), .. }] if why.contains("a.md~~") && why.contains("open a.md") && *p == path),
            "{answers:?}"
        );
        assert_eq!(
            (
                fs::read_to_string(&path).unwrap(),
                fs::read_to_string(backup(&path)).unwrap()
            ),
            ("outside\n".to_string(), "before\n".to_string())
        );
        assert!(!target.exists());
    }
}

// WRITE-23 (S73-1), COMP-6: a new file with the name of a backup that waits with no file is not
// made: the refusal names the path, and the look of the core gets the backup as a version, so the
// question of the recovery shows.
#[test]
fn a_new_file_over_an_orphan_backup_asks_for_it() {
    use crate::core::app::{FileOp, Refusal};
    let (path, context) = file("make-orphan");
    fs::remove_file(&path).unwrap();
    fs::write(backup(&path), "before\n").unwrap();
    let answers = file_op(
        &context,
        FileOp::Make {
            path: path.clone(),
            title: Some("A".into()),
            template: None,
        },
    );
    assert!(
        matches!(&answers[..], [Msg::FileDone { result: Err(Refusal::Waits { path: p, .. }), .. }] if *p == path),
        "{answers:?}"
    );
    assert!(!path.exists());
    let both = Found::Both(Versions {
        file: Version::Missing,
        backup: text("before\n"),
    });
    assert_eq!(
        found(&context, BackupCmd::Look { path: path.clone() }),
        both
    );
}

// WRITE-19, WRITE-30 (S74-13, m15): a keep over a backup that is there writes nothing and tells
// the two files as they are.
#[test]
fn a_keep_over_a_backup_tells_it() {
    let (path, context) = file("keep-over");
    fs::write(backup(&path), "older\n").unwrap();
    let told = found(
        &context,
        BackupCmd::Keep {
            path: path.clone(),
            text: "zendo\n".into(),
        },
    );
    assert_eq!(
        told,
        Found::Both(Versions {
            file: text("outside\n"),
            backup: text("older\n")
        })
    );
    assert_eq!(fs::read_to_string(backup(&path)).unwrap(), "older\n");
}

// WRITE-23, WRITE-26 (S73-9), COMP-6: a move onto the name of a file whose backup waits with no
// file is refused as a new file of that name is: the moved note stays, and the refusal names the
// target, whose look shows the question.
#[test]
fn a_move_onto_an_orphan_backup_waits_for_it() {
    use crate::core::app::{FileOp, Refusal};
    let (path, context) = file("move-onto-orphan");
    let target = path.with_file_name("b.md");
    fs::write(backup(&target), "before\n").unwrap();
    let answers = file_op(
        &context,
        FileOp::Move {
            old: path.clone(),
            target: target.clone(),
            done: Some("renamed"),
        },
    );
    assert!(
        matches!(&answers[..], [Msg::FileDone { result: Err(Refusal::Waits { path: p, why }), .. }] if why.contains("b.md~~") && *p == target),
        "{answers:?}"
    );
    assert!(path.exists() && !target.exists());
}

/// The answer holds no text larger than `large` bytes: a large version is its bytes and hash.
fn no_large_text(found: &Found, large: usize) -> bool {
    let small = |version: &Version| version.text().is_none_or(|text| text.len() <= large);
    !matches!(found, Found::Both(versions) if !small(&versions.file) || !small(&versions.backup))
}

/// `n` lines of 12 bytes from `from` on.
fn big(from: usize, n: usize) -> String {
    (from..from + n).map(|n| format!("line {n:06}\n")).collect()
}

// A6W-110, DOC-27: the look, the keep and a choice over a file that changed since the question,
// of a file larger than the budget of the windows of a document, give the core the bytes and the
// hash of each large version, never its text; the hashes are the ones that a choice names.
#[test]
fn a_large_file_and_its_backup_reach_the_core_without_their_text() {
    let (path, mut context) = file("large");
    context.large = 1024;
    let (outside, zendo) = (big(0, 200), big(1, 200));
    fs::write(&path, &outside).unwrap();
    fs::write(backup(&path), &zendo).unwrap();
    let large = |text: &str| Version::Large {
        len: text.len() as u64,
        hash: BaseHash::of(text),
    };
    let look = found(&context, BackupCmd::Look { path: path.clone() });
    assert_eq!(
        look,
        Found::Both(Versions {
            file: large(&outside),
            backup: large(&zendo)
        })
    );
    let keep = found(
        &context,
        BackupCmd::Keep {
            path: path.clone(),
            text: big(2, 200),
        },
    );
    assert!(
        matches!(&keep, Found::Both(_)) && no_large_text(&keep, 1024),
        "{keep:?}"
    );
    // The file changed since the question: the choice changes neither file and tells both again.
    let shown = BackupCmd::Choose {
        path: path.clone(),
        keep: Side::Backup,
        file: Some(BaseHash::of(&big(5, 200))),
        backup: Some(BaseHash::of(&zendo)),
    };
    let again = found(&context, shown);
    assert_eq!(again, look);
    assert_eq!(
        (
            fs::read_to_string(&path).unwrap(),
            fs::read_to_string(backup(&path)).unwrap()
        ),
        (outside.clone(), zendo.clone())
    );
    // The hashes of the answer choose: the backup takes the place of the file.
    let Found::Both(Versions { file, backup: kept }) = again else {
        panic!()
    };
    let choose = BackupCmd::Choose {
        path: path.clone(),
        keep: Side::Backup,
        file: file.hash(),
        backup: kept.hash(),
    };
    assert_eq!(found(&context, choose), Found::Chosen(Side::Backup));
    assert_eq!(fs::read_to_string(&path).unwrap(), zendo);
    assert!(!backup(&path).exists());
}

// A6W-110: a small file and its backup still reach the core as their texts (WRITE-20).
#[test]
fn a_small_file_reaches_the_core_with_its_text() {
    let (path, mut context) = file("small-large");
    context.large = 1024;
    fs::write(backup(&path), "zendo\n").unwrap();
    assert_eq!(
        found(&context, BackupCmd::Look { path }),
        Found::Both(Versions {
            file: text("outside\n"),
            backup: text("zendo\n")
        })
    );
}

// ADR 0043, COMP-6: the commands of the backups answer with the news of the backups only.
const _: fn(&Context, backup_io::Cmd) -> backup_io::News = super::reconcile;
