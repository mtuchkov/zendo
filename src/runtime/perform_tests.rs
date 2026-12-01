//! The commands on real files, each test in a folder of its own.
use std::path::PathBuf;

use super::{Context, perform};
use crate::core::app::{Cmd, FileOp, Msg, Refusal};

/// A clean folder for the test `name`. Its name holds no process id, so this setup step removes
/// what an interrupted earlier run left behind; it holds a number of the checkout, so the same
/// test in a second checkout has a folder of its own.
fn folder(name: &str) -> PathBuf {
    use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
    let checkout = BuildHasherDefault::<DefaultHasher>::default().hash_one(env!("CARGO_MANIFEST_DIR"));
    let dir = std::env::temp_dir().join(format!("zendo-perform-{name}-{checkout:016x}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn one(command: Cmd) -> Msg {
    let mut messages = perform(command, &Context::default());
    assert_eq!(messages.len(), 1, "one answer for one command (COMMAND-2)");
    messages.remove(0)
}

fn done(op: FileOp) -> Result<Option<String>, Refusal> {
    match one(Cmd::File(op)) {
        Msg::FileDone { result, .. } => result,
        other => panic!("not the answer of a file operation: {other:?}"),
    }
}

#[test]
fn a_new_note_gets_a_free_name_when_a_file_is_there() {
    // NOTE-35: a new note does not take a file that is there; the core hears of the file that
    // the note got, and the commands that wait with the first name go to that file.
    let dir = folder("write-new");
    let (asked, free) = (dir.join("a.md"), dir.join("a-2.md"));
    let context = Context::default();
    let write = |body: &str, base: Option<&str>, new| perform(Cmd::WriteNote { path: asked.clone(), body: body.into(), base: base.map(str::to_string), new }, &context);
    assert!(matches!(&write("mine\n", None, true)[..], [Msg::NoteWritten { path, result: Ok(_) }] if *path == asked), "no file is there: the name of the core");
    std::fs::write(&asked, "theirs\n").unwrap();
    let answers = write("mine\n", None, true);
    assert!(matches!(&answers[..], [Msg::NotePlaced { asked: a, at }, Msg::NoteWritten { path, result: Ok(_) }] if *a == asked && *at == free && *path == free), "{answers:?}");
    assert_eq!((std::fs::read_to_string(&asked).unwrap(), std::fs::read_to_string(&free).unwrap()), ("theirs\n".to_string(), "mine\n".to_string()));
    // A write that waited in the queue with the first name goes to the file of the note.
    let answers = write("mine two\n", Some("mine"), false);
    assert!(matches!(&answers[..], [Msg::NoteWritten { path, result: Ok(_) }] if *path == free), "{answers:?}");
    assert_eq!(std::fs::read_to_string(&asked).unwrap(), "theirs\n");
    // The core follows the file: the first name is the file of the other program again.
    assert!(perform(Cmd::NoteFollowed { asked: asked.clone() }, &context).is_empty());
    let answers = write("theirs two\n", Some("theirs"), false);
    assert!(matches!(&answers[..], [Msg::NoteWritten { path, result: Ok(_) }] if *path == asked), "{answers:?}");
    assert_eq!(std::fs::read_to_string(&free).unwrap(), "mine two\n");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_write_is_refused_when_the_file_changed() {
    // WRITE-13, WRITE-15: the file is written only while it holds what the core knows.
    let dir = folder("write-base");
    let path = dir.join("a.md");
    let write = |body: &str, base: Option<&str>| one(Cmd::WriteNote { path: path.clone(), body: body.into(), base: base.map(str::to_string), new: false });
    assert!(matches!(write("one\n", None), Msg::NoteWritten { result: Ok(text), .. } if text == "one"), "a new file");
    assert!(matches!(write("two\n", Some("one")), Msg::NoteWritten { result: Ok(text), .. } if text == "two"));
    std::fs::write(&path, "outside\n").unwrap();
    assert!(matches!(write("three\n", Some("two")), Msg::NoteOutside { disk, .. } if disk == "outside"));
    assert!(matches!(write("mine\n", None), Msg::NoteOutside { disk, .. } if disk == "outside"), "a file that the core does not know");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "outside\n", "a refused write changes nothing");
    std::fs::remove_file(&path).unwrap();
    assert!(matches!(write("back\n", Some("outside")), Msg::NoteWritten { result: Ok(_), .. }), "a file that is gone takes the write");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_move_makes_its_folder_and_keeps_a_file_that_is_there() {
    // FILES-13: the target folder is made; a target that exists is not written over.
    let dir = folder("move");
    let (a, b) = (dir.join("a.md"), dir.join("b.md"));
    std::fs::write(&a, "a").unwrap();
    std::fs::write(&b, "b").unwrap();
    assert_eq!(done(FileOp::Move { old: a.clone(), target: b.clone(), done: Some("renamed") }), Err(Refusal::Exists));
    assert_eq!(std::fs::read_to_string(&b).unwrap(), "b");
    let deep = dir.join("new/folder/a.md");
    assert_eq!(done(FileOp::Move { old: a.clone(), target: deep.clone(), done: Some("moved") }), Ok(None));
    assert!(!a.exists() && std::fs::read_to_string(&deep).unwrap() == "a");
    assert!(matches!(done(FileOp::Move { old: a, target: dir.join("c.md"), done: None }), Err(Refusal::Failed(_))), "no file to move");
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_new_note_gets_its_title_in_the_template() {
    // FILES-10: the first heading of the template of the folder becomes the title.
    let dir = folder("make");
    let template = dir.join("template.md");
    std::fs::write(&template, "---\nstatus: draft\n---\n# [Title]\n\n## Scope\n").unwrap();
    let path = dir.join("specs/audit-log.md");
    let made = done(FileOp::Make { path: path.clone(), title: Some("Audit log".into()), template: Some(template) });
    assert_eq!(made.clone().unwrap().as_deref(), Some("---\nstatus: draft\n---\n# Audit log\n\n## Scope\n"));
    assert_eq!(std::fs::read_to_string(&path).ok(), made.unwrap());
    assert_eq!(done(FileOp::Make { path: path.clone(), title: Some("Other".into()), template: None }), Err(Refusal::Exists));
    assert_eq!(done(FileOp::Make { path: dir.join("code.rs"), title: None, template: None }), Ok(Some(String::new())), "a file that is not markdown is empty");
    assert_eq!(done(FileOp::Make { path: dir.join("plain.md"), title: Some("Plain".into()), template: None }), Ok(Some("# Plain\n\n".into())));
    assert_eq!(done(FileOp::MakeFolder { path: dir.join("a/b") }), Ok(None));
    assert!(dir.join("a/b").is_dir());
    assert_eq!(done(FileOp::Delete { path: path.clone() }), Ok(None));
    assert!(!path.exists());
    std::fs::remove_dir_all(dir).unwrap();
}
