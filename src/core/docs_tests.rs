//! The docs group without the root (COMP-4, COMP-7).
use super::*;
use crate::app::{Cmd, Effect, FilesMsg};
use crate::docs::notes::Note;
use std::path::{Path, PathBuf};

fn note(path: &str, body: &str) -> Note {
    Note::of(Path::new(path), body.into(), chrono::Local::now())
}

/// The ticket of the load that the library asked for.
fn load(d: &mut Docs) -> crate::app::Ticket {
    d.update(Msg::Files(FilesMsg::Reload));
    let asks = std::mem::take(&mut d.files.asks);
    asks.into_iter().find_map(|c| if let Cmd::LoadNotes { ticket, .. } = c { Some(ticket) } else { None }).expect("a load")
}

// COMP-7, TICKET-1, WRITE-13: the group tells the library which documents wait for a write, so a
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
