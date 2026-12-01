//! The docs group without the root (COMP-4, COMP-7).
use super::*;
use crate::core::app::{Cmd, Effect, FilesMsg};
use crate::docs::notes::Note;
use std::path::{Path, PathBuf};

fn note(path: &str, body: &str) -> Note {
    Note::of(Path::new(path), body.into(), chrono::Local::now())
}

/// The ticket of the load that the library asked for.
fn load(d: &mut Docs) -> crate::core::app::Ticket {
    let outs = d.update(Msg::Files(FilesMsg::Reload));
    outs.into_iter().find_map(|o| if let Out::Cmd(Cmd::LoadNotes { ticket, .. }) = o { Some(ticket) } else { None }).expect("a load")
}

// COMP-7, TICKET-1: the group tells the library which documents wait for a write, so a
// load keeps the text of the model for them; an older load changes nothing.
#[test]
fn a_load_keeps_the_text_that_waits_for_its_write() {
    let mut d = Docs::default();
    let path = PathBuf::from("/r/docs/notes/a.md");
    let first = load(&mut d);
    let out = d.update(Msg::Files(FilesMsg::Loaded { ticket: first, notes: vec![note("/r/docs/notes/a.md", "mine")], gone: vec![], waiting: vec![] }));
    assert!(matches!(&out[..], [Out::Files(Effect::Loaded)]));
    d.writes.ask(&path, "mine", None);
    let second = load(&mut d);
    let old = d.update(Msg::Files(FilesMsg::Loaded { ticket: first, notes: vec![], gone: vec![], waiting: vec![] }));
    assert!(old.is_empty(), "an older load");
    d.update(Msg::Files(FilesMsg::Loaded { ticket: second, notes: vec![note("/r/docs/notes/a.md", "disk")], gone: vec![], waiting: vec![] }));
    assert_eq!(d.files.notes()[0].body, "mine", "the write of the model waits");
}

// COMP-7, FILES-13: a file that moved takes its writes that wait with it.
#[test]
fn a_moved_file_takes_its_waiting_writes() {
    let mut d = Docs::default();
    let (old, new) = (PathBuf::from("/r/docs/notes/a.md"), PathBuf::from("/r/docs/notes/b.md"));
    d.update(Msg::Write { path: old.clone(), body: "mine".into(), at: chrono::Local::now() });
    d.update(Msg::Moved { old: old.clone(), new: new.clone(), editors: true });
    assert!(d.writes.waits(&new) && !d.writes.waits(&old));
}

// COMP-7, UNDO-13, WRITE-12: a change outside while a write waits merges, and the editor that
// writes the document takes the merged text.
#[test]
fn a_change_outside_reaches_the_editor() {
    let mut d = Docs::default();
    let path = PathBuf::from("/r/docs/notes/a.md");
    crate::core::editor::update(&mut d.writer, crate::core::editor::Msg::StartOn { text: "one\nmine".into(), path: path.clone() });
    crate::core::editor::update(&mut d.writer, crate::core::editor::Msg::Mode(crate::core::app::Mode::Write));
    d.update(Msg::Write { path: path.clone(), body: "one\nmine\n".into(), at: chrono::Local::now() });
    let out = d.update(Msg::Outside { path: path.clone(), disk: "theirs\none".into(), at: chrono::Local::now() });
    assert!(matches!(&out[..], [Out::Write { .. }]), "{out:?}");
    assert!(d.writer.editor().text().contains("theirs"), "{}", d.writer.editor().text());
}

// COMP-5: the date of today reaches the library, for the notes of today.
#[test]
fn the_date_of_today_reaches_the_library() {
    let mut d = Docs::default();
    let day = chrono::NaiveDate::from_ymd_opt(2030, 1, 2).expect("a date");
    d.update(Msg::Files(FilesMsg::Today(day)));
    assert_eq!(d.files.today, day);
}

// DOC-1: one text for both modes: in read mode the editor holds the text of the open document, and
// takes a change of it from outside with a new version.
#[test]
fn the_editor_holds_the_open_document_in_read_mode() {
    let mut d = Docs::default();
    let path = PathBuf::from("/r/docs/notes/a.md");
    let ticket = load(&mut d);
    d.update(Msg::Files(FilesMsg::Loaded { ticket, notes: vec![note("/r/docs/notes/a.md", "# A\n\none\n")], gone: vec![], waiting: vec![] }));
    d.update(Msg::Files(FilesMsg::Open(path.clone())));
    assert_eq!((d.writer.path(), d.writer.editor().text()), (Some(&path), "# A\n\none".to_string()));
    let before = d.writer.editor().version();
    d.update(Msg::Files(FilesMsg::HasText { path: path.clone(), body: "# A\n\ntwo\n".into(), at: chrono::Local::now() }));
    assert_eq!(d.writer.editor().text(), "# A\n\ntwo");
    assert!(d.writer.editor().version() > before, "a change from outside is a new version");
}
