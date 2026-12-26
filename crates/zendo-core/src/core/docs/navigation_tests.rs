//! The navigation group alone (COMP-4): its model, its messages with the facts of the editors and
//! the storage group, and what it asks of them.
use super::{Msg, Navigation, Out, library};
use crate::core::shared::Ticket;
use crate::core::shared::disk::{Seen, Stamp};
use crate::core::shared::library_io::News;
use crate::core::shared::note::Note;
use crate::core::times;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use zendo_test_support::testing;

/// A note of the tests with `body`.
fn note(path: &str, body: &str) -> Note {
    Note::of(Path::new(path), body.to_string(), testing::clock().1)
}

/// The ticket of the load that a reload of the group asks for.
fn load(n: &mut Navigation) -> Ticket {
    let outs = n.update(Msg::library_reload(), times::now());
    outs.into_iter()
        .find_map(|out| match out {
            Out::Load { ticket, .. } => Some(ticket),
            _ => None,
        })
        .expect("a load")
}

// WRITE-31, COMP-3: the documents of a load are news, which the library takes with the files
// whose write waits: the group gives them to the docs group, which knows them.
#[test]
fn a_load_goes_up_as_news_for_the_facts_of_the_writes() {
    let mut n = Navigation::default();
    let ticket = load(&mut n);
    let outs = n.update(
        Msg::Library(library::Msg::Loaded {
            ticket,
            notes: vec![note("/r/docs/notes/a.md", "disk")],
            gone: vec![],
            waiting: vec![],
            busy: vec![],
            held: None,
        }),
        times::now(),
    );
    assert!(
        matches!(
            &outs[..],
            [Out::LoadNews(News::Loaded { ticket: t, notes, .. })] if *t == ticket && notes.len() == 1
        ),
        "{outs:?}"
    );
}

// WRITE-12, WRITE-13, COMP-7: the newest load keeps the text of a document whose write waits, and
// asks the docs group to give the changes of the others to the editors before the root takes it.
#[test]
fn the_newest_load_keeps_a_waiting_text_and_asks_for_the_editors() {
    let mut n = Navigation::default();
    let a = PathBuf::from("/r/docs/notes/a.md");
    let first = load(&mut n);
    let news = |ticket, body: &str| Msg::LibraryNews {
        news: News::Loaded {
            ticket,
            notes: vec![note("/r/docs/notes/a.md", body)],
            gone: vec![],
            busy: vec![],
        },
        held: None,
    };
    n.update(news(first, "mine"), times::now());
    let second = load(&mut n);
    // The storage group told that the write of `a` waits: the library keeps it.
    n.update(Msg::WritesWait(vec![a.clone()]), times::now());
    let outs = n.update(news(second, "disk"), times::now());
    assert!(
        matches!(
            &outs[..],
            [
                Out::LoadWaits(None),
                Out::Saw { .. },
                Out::Loaded,
                Out::Library(library::Out::Loaded),
                ..
            ]
        ),
        "{outs:?}"
    );
    assert_eq!(n.body_of(&a), Some("mine"), "the write of the model waits");
}

// S76-22, A6W-91, TICKET-6: a load names the open note, and the next load replaces it; the docs
// group adds the files of the failed writes.
#[test]
fn a_load_names_the_load_that_it_replaces() {
    let mut n = Navigation::default();
    let first = load(&mut n);
    let outs = n.update(Msg::library_reload(), times::now());
    assert!(
        matches!(
            &outs[..],
            [Out::LoadWaits(_), Out::Load { replaces: Some(old), open: None, .. }] if *old == first
        ),
        "{outs:?}"
    );
}

// WRITE-23, COMP-3: a reload that the storage group asks for goes up as it is: the load, with no
// move to follow.
#[test]
fn a_reload_of_the_storage_group_goes_up_as_the_load() {
    let mut n = Navigation::default();
    let outs = n.update(Msg::LoadAgain, times::now());
    assert!(
        matches!(&outs[..], [Out::LoadWaits(Some(w)), Out::Load { ticket, .. }] if w == ticket),
        "{outs:?}"
    );
}

// WRITE-13, FILES-13: the text that the storage group gives and a move that the docs group
// follows go to the library, which tells nothing for them.
#[test]
fn a_text_and_a_move_go_to_the_library_quietly() {
    let mut n = Navigation::default();
    let a = PathBuf::from("/r/docs/notes/a.md");
    let b = PathBuf::from("/r/docs/notes/b.md");
    let text = Msg::HasText {
        path: a.clone(),
        body: "text".into(),
    };
    assert!(n.update(text, times::now()).is_empty());
    let moved = Msg::Moved { old: a, new: b };
    assert!(n.update(moved, times::now()).is_empty());
}

// WRITE-13, S76-27: a save goes on the text that the library has under the first of the names of
// the save that it knows; a name that it does not know gives none.
#[test]
fn a_save_goes_on_the_text_that_the_library_has() {
    let mut n = Navigation::default();
    let (gone, a) = (
        PathBuf::from("/r/docs/notes/gone.md"),
        PathBuf::from("/r/docs/notes/a.md"),
    );
    let ticket = load(&mut n);
    let news = Msg::LibraryNews {
        news: News::Loaded {
            ticket,
            notes: vec![note("/r/docs/notes/a.md", "disk")],
            gone: vec![],
            busy: vec![],
        },
        held: None,
    };
    n.update(news, times::now());
    let save = |names| Msg::SaveBase {
        path: a.clone(),
        body: "mine".into(),
        new: false,
        names,
    };
    let outs = n.update(save(vec![gone.clone(), a.clone()]), times::now());
    assert!(
        matches!(&outs[..], [Out::SaveOn { path, known: Some(k), .. }]
            if *path == a && k.as_ref() == "disk"),
        "{outs:?}"
    );
    let outs = n.update(save(vec![gone]), times::now());
    assert!(
        matches!(&outs[..], [Out::SaveOn { known: None, .. }]),
        "a name that the library does not know: {outs:?}"
    );
}

// WRITE-31, COMP-3: the group gives each change of the load that waits first of its outs, also
// when an update that one of its outs starts in the group changes the load: a look with backups
// that changed the notes gives the backups, then loads again, and the new load comes first.
#[test]
fn the_load_that_waits_comes_first_of_the_outs_of_the_group() {
    let mut n = Navigation::default();
    let backup = Stamp {
        file: None,
        backup: Some((SystemTime::UNIX_EPOCH, 1)),
    };
    let look = |number: u64, notes: usize| Seen {
        repo: true,
        notes: (
            notes,
            Some(SystemTime::UNIX_EPOCH + Duration::from_secs(number)),
        ),
        backups: [(PathBuf::from("/r/docs/notes/a.md"), backup)].into(),
        number,
        ..Seen::default()
    };
    n.update(
        Msg::Library(library::Msg::Seen(Box::new(look(1, 2)))),
        times::now(),
    );
    let outs = n.update(
        Msg::Library(library::Msg::Seen(Box::new(look(2, 3)))),
        times::now(),
    );
    let load = outs.iter().find_map(|o| match o {
        Out::Load { ticket, .. } => Some(*ticket),
        _ => None,
    });
    assert!(load.is_some(), "the changed notes load again: {outs:?}");
    assert!(
        outs.iter().any(|o| matches!(o, Out::Backups(_)))
            && outs.iter().any(|o| matches!(o, Out::Touched)),
        "{outs:?}"
    );
    assert!(
        matches!(outs.first(), Some(Out::LoadWaits(w)) if *w == load),
        "{outs:?}"
    );
}
