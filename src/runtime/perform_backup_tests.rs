//! The commands of a backup that waits, on real files, each test in a folder of its own.
use std::path::{Path, PathBuf};

use crate::runtime::perform::{Context, perform};
use crate::core::app::conflicts::{Found, Reconcile, Side, Version, Versions};
use crate::core::app::{BaseHash, Cmd, Msg};

/// The file `a.md` with "outside\n" in a clean folder of the test `name`, and the context of its
/// commands, with its lock files beside the folder.
fn file(name: &str) -> (PathBuf, Context) {
    let top = crate::runtime::test_folder::temp(&format!("zendo-backup-cmd-{name}"));
    let _ = std::fs::remove_dir_all(&top);
    std::fs::create_dir_all(top.join("files")).unwrap();
    let mut context = Context::new(top.join("files"));
    context.locks = top.join("locks");
    let path = top.join("files/a.md");
    std::fs::write(&path, "outside\n").unwrap();
    (path, context)
}

fn backup(path: &Path) -> PathBuf {
    crate::atomic::backup_of(path)
}

fn found(context: &Context, r: Reconcile) -> Found {
    let path = r.path().clone();
    match &perform(Cmd::Reconcile(r), context)[..] {
        [Msg::Backup { path: told, found }] if *told == path => found.clone(),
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
    let told = found(&context, Reconcile::Keep { path: path.clone(), text: "zendo\n".into() });
    assert_eq!(told, Found::Both(Versions { file: text("outside\n"), backup: text("zendo\n") }));
    assert_eq!(std::fs::read_to_string(backup(&path)).unwrap(), "zendo\n");
}

// WRITE-23: a look tells the two files, or that no backup is there.
#[test]
fn the_look_tells_the_versions() {
    let (path, context) = file("look");
    assert_eq!(found(&context, Reconcile::Look { path: path.clone() }), Found::None);
    std::fs::write(backup(&path), b"\xff\xfe").unwrap();
    let told = found(&context, Reconcile::Look { path: path.clone() });
    assert_eq!(told, Found::Both(Versions { file: text("outside\n"), backup: Version::Bytes(BaseHash::of_bytes(b"\xff\xfe")) }));
}

// WRITE-23, WRITE-17: the backup of a write of a second zendo is not one that waits.
#[test]
fn the_look_of_a_file_that_a_second_zendo_writes_is_busy() {
    let (path, context) = file("look-busy");
    let _held = crate::atomic::lock(&context.locks, &path).unwrap();
    std::fs::write(backup(&path), "before\n").unwrap();
    assert_eq!(found(&context, Reconcile::Look { path }), Found::Busy);
}

// WRITE-29: the choice goes to the disk while the two files hold what the question showed.
#[test]
fn the_choice_of_each_side_goes_to_the_disk() {
    let (path, context) = file("choose");
    let choose = |keep| Reconcile::Choose { path: path.clone(), keep, file: Some(BaseHash::of("outside\n")), backup: Some(BaseHash::of("zendo\n")) };
    std::fs::write(backup(&path), "zendo\n").unwrap();
    assert_eq!(found(&context, choose(Side::Backup)), Found::Chosen(Side::Backup));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "zendo\n");
    assert!(!backup(&path).exists());
    std::fs::write(&path, "outside\n").unwrap();
    std::fs::write(backup(&path), "zendo\n").unwrap();
    assert_eq!(found(&context, choose(Side::File)), Found::Chosen(Side::File));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "outside\n");
    assert!(!backup(&path).exists());
}

// WRITE-29: a file that changed after the question changes neither file, and the answer tells the
// two files again.
#[test]
fn a_choice_over_a_changed_file_changes_nothing() {
    let (path, context) = file("choose-changed");
    std::fs::write(backup(&path), "zendo\n").unwrap();
    std::fs::write(&path, "again\n").unwrap();
    let choose = Reconcile::Choose { path: path.clone(), keep: Side::Backup, file: Some(BaseHash::of("outside\n")), backup: Some(BaseHash::of("zendo\n")) };
    assert_eq!(found(&context, choose), Found::Both(Versions { file: text("again\n"), backup: text("zendo\n") }));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "again\n");
    assert_eq!(std::fs::read_to_string(backup(&path)).unwrap(), "zendo\n");
}

// WRITE-26: a write of a file whose backup waits writes nothing, and tells the two files: it does
// not fail.
#[test]
fn a_write_over_a_backup_that_waits_tells_the_versions() {
    let (path, context) = file("write-waits");
    std::fs::write(backup(&path), "zendo\n").unwrap();
    let write = Cmd::WriteNote { path: path.clone(), body: "new\n".into(), base: Some(BaseHash::of("outside\n")), queued: false, new: false };
    let answers = perform(write, &context);
    let both = Found::Both(Versions { file: text("outside\n"), backup: text("zendo\n") });
    assert!(matches!(&answers[..], [Msg::Backup { found, .. }] if *found == both), "{answers:?}");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "outside\n");
    assert_eq!(std::fs::read_to_string(backup(&path)).unwrap(), "zendo\n");
}

/// The answers of a file operation `op`.
fn file_op(context: &Context, op: crate::core::app::FileOp) -> Vec<Msg> {
    perform(Cmd::File(op), context)
}

// WRITE-26, WRITE-23, FAIL-7 (S73-1): a move or a delete of a file whose backup waits changes
// neither file: the refusal names the backup and the step, and the core gets the two versions, so
// that the question of the backup shows.
#[test]
fn a_move_or_a_delete_waits_for_the_backup() {
    use crate::core::app::{FileOp, Refusal};
    let (path, context) = file("move-delete");
    std::fs::write(backup(&path), "before\n").unwrap();
    let target = path.with_file_name("b.md");
    for op in [FileOp::Delete { path: path.clone() }, FileOp::Move { old: path.clone(), target: target.clone(), done: Some("renamed") }] {
        let answers = file_op(&context, op);
        assert!(matches!(&answers[..], [Msg::FileDone { result: Err(Refusal::Failed(why)), .. }, Msg::Backup { found: Found::Both(_), .. }] if why.contains("a.md~~") && why.contains("open a.md")), "{answers:?}");
        assert_eq!((std::fs::read_to_string(&path).unwrap(), std::fs::read_to_string(backup(&path)).unwrap()), ("outside\n".to_string(), "before\n".to_string()));
        assert!(!target.exists());
    }
}

// WRITE-23 (S73-1): a new file with the name of a backup that waits with no file is not made: the
// core gets the backup as a version, and the question of the recovery shows.
#[test]
fn a_new_file_over_an_orphan_backup_asks_for_it() {
    use crate::core::app::{FileOp, Refusal};
    let (path, context) = file("make-orphan");
    std::fs::remove_file(&path).unwrap();
    std::fs::write(backup(&path), "before\n").unwrap();
    let answers = file_op(&context, FileOp::Make { path: path.clone(), title: Some("A".into()), template: None });
    let both = Found::Both(Versions { file: Version::Missing, backup: text("before\n") });
    assert!(matches!(&answers[..], [Msg::FileDone { result: Err(Refusal::Failed(_)), .. }, Msg::Backup { found, .. }] if *found == both), "{answers:?}");
    assert!(!path.exists());
}

// WRITE-19, WRITE-30 (S74-13, m15): a keep over a backup that is there writes nothing and tells
// the two files as they are.
#[test]
fn a_keep_over_a_backup_tells_it() {
    let (path, context) = file("keep-over");
    std::fs::write(backup(&path), "older\n").unwrap();
    let told = found(&context, Reconcile::Keep { path: path.clone(), text: "zendo\n".into() });
    assert_eq!(told, Found::Both(Versions { file: text("outside\n"), backup: text("older\n") }));
    assert_eq!(std::fs::read_to_string(backup(&path)).unwrap(), "older\n");
}

// WRITE-23, WRITE-26 (S73-9): a move onto the name of a file whose backup waits with no file is
// refused as a new file of that name is: the moved note stays, and the question shows.
#[test]
fn a_move_onto_an_orphan_backup_waits_for_it() {
    use crate::core::app::{FileOp, Refusal};
    let (path, context) = file("move-onto-orphan");
    let target = path.with_file_name("b.md");
    std::fs::write(backup(&target), "before\n").unwrap();
    let answers = file_op(&context, FileOp::Move { old: path.clone(), target: target.clone(), done: Some("renamed") });
    let both = Found::Both(Versions { file: Version::Missing, backup: text("before\n") });
    assert!(matches!(&answers[..], [Msg::FileDone { result: Err(Refusal::Failed(why)), .. }, Msg::Backup { path: p, found }] if why.contains("b.md~~") && *p == target && *found == both), "{answers:?}");
    assert!(path.exists() && !target.exists());
}
