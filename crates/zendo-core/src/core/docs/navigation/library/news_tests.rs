//! The library alone takes the news of the runtime (COMP-4, COMP-6): a model and a news, and its
//! outs, with no other component.
use crate::core::docs::navigation::library::{Answer, Library, Msg, News, Out};
use crate::core::shared::Ticket;
use crate::core::shared::disk::{Seen, Stamp};
use crate::core::shared::note::Note;
use crate::core::times;
use crate::text::markdown::Kept;
use std::path::PathBuf;
use std::time::{Duration, SystemTime};
use zendo_test_support::testing;

/// Two blank libraries that wait for the same load, and its ticket.
fn twins() -> (Library, Library, Ticket) {
    let blank = || Library::blank(PathBuf::from("/r"), PathBuf::from("/r/docs"), times::now());
    let (mut a, mut b) = (blank(), blank());
    let Out::Load { ticket, .. } = a.reload() else {
        panic!("no load asked")
    };
    let _ = b.reload();
    (a, b, ticket)
}

/// The news `news` for `library` at the time of the test, with the paths that wait `waiting`.
/// The library keeps the paths that wait as the storage group tells them (`Msg::WritesWait`).
fn told(library: &mut Library, news: News, waiting: Vec<PathBuf>) -> Vec<Out> {
    let kept = library.update(Msg::WritesWait(waiting), times::now());
    assert!(kept.is_empty(), "{kept:?}");
    library.update(Msg::News { news, held: None }, times::now())
}

/// The documents of the load `ticket`: each path with its text.
fn load(ticket: Ticket, notes: &[(&PathBuf, &str)], busy: Vec<PathBuf>) -> News {
    let note = |(path, body): &(&PathBuf, &str)| Note::of(path, *body, testing::clock().1);
    News::Loaded {
        ticket,
        notes: notes.iter().map(note).collect(),
        gone: Vec::new(),
        busy,
    }
}

// COMP-6, ADR 0048: the library takes a news in its own update; the documents of a load are its
// message, and the load leaves out the documents whose write waits and the reads that a second
// zendo held: the library keeps its own version of each.
#[test]
fn the_library_takes_a_load_with_the_paths_that_wait() {
    let (mut library, _, ticket) = twins();
    let (busy, waits) = (PathBuf::from("/r/docs/b.md"), PathBuf::from("/r/docs/w.md"));
    let first = load(
        ticket,
        &[(&busy, "# B\nold\n"), (&waits, "# W\nold\n")],
        Vec::new(),
    );
    let first = told(&mut library, first, Vec::new());
    assert!(
        matches!(
            &first[..],
            [Out::LoadWaits(None), Out::Saw { .. }, Out::Loaded, ..]
        ),
        "the newest load tells what it saw first, after the change of the load that waits: {first:?}"
    );
    let Out::Load { ticket, .. } = library.reload() else {
        panic!("no load asked")
    };
    let next = load(
        ticket,
        &[(&busy, "# B\nnew\n"), (&waits, "# W\nnew\n")],
        vec![busy.clone()],
    );
    let next = told(&mut library, next, vec![waits.clone()]);
    assert!(
        matches!(
            &next[..],
            [Out::LoadWaits(None), Out::Saw { .. }, Out::Loaded, ..]
        ),
        "{next:?}"
    );
    assert_eq!(
        library.body_of(&busy),
        Some("# B\nold\n"),
        "a read that a second zendo held"
    );
    assert_eq!(
        library.body_of(&waits),
        Some("# W\nold\n"),
        "a document whose write waits"
    );
    // S71-27: the library keeps the busy reads of the load; the end of the backup of one, the end
    // of the write of a second zendo, is a change that the next look tells.
    let look = |backups: &[&PathBuf]| Seen {
        notes: (2, Some(SystemTime::UNIX_EPOCH + Duration::from_secs(10))),
        backups: backups
            .iter()
            .map(|p| ((*p).clone(), Stamp::default()))
            .collect(),
        ..Seen::default()
    };
    assert!(!library.seen(look(&[&busy]), 0).notes, "the first look");
    assert!(
        !library.seen(look(&[&busy]), 0).notes,
        "the write still goes"
    );
    assert!(
        library.seen(look(&[]), 0).notes,
        "the write of the busy read ended"
    );
}

// COMP-6, DOC-9, S71-21: the answer of an open is the message of an open with its answer: a file
// that could not be read shows and says why; the blocks of its body are for the editor, and only an
// open gives them, once.
#[test]
fn the_library_takes_an_open_and_gives_back_its_blocks() {
    let (mut news, mut msg, _) = twins();
    let path = PathBuf::from("/r/docs/a.md");
    let Some(Out::Open { ticket, .. }) = news.open(path.clone(), testing::now()) else {
        panic!("an open")
    };
    let _ = msg.open(path.clone(), testing::now());
    let mut opened = News::Opened {
        ticket,
        path: path.clone(),
        read: None,
        kept: Some(Box::new(Kept::new(true))),
        refused: Some("locked".to_string()),
    };
    let blocks = opened.take_blocks().map(|(at, _)| at);
    assert_eq!(blocks, Some(path.clone()));
    assert!(opened.take_blocks().is_none(), "the blocks are taken once");
    let outs = told(&mut news, opened, Vec::new());
    let unreadable = Out::Unreadable {
        path: path.clone(),
        why: "locked".to_string(),
    };
    assert!(outs.contains(&unreadable), "{outs:?}");
    let answer = Answer::Refused("locked".to_string());
    let want = msg.update(
        Msg::Opened {
            ticket,
            path,
            read: None,
            answer,
        },
        times::now(),
    );
    assert_eq!(outs, want);
    assert!(News::Sync(None).take_blocks().is_none());
}

// COMP-6, DOC-9: the note that an open read is the version of its document that the library keeps.
#[test]
fn the_library_keeps_the_note_that_an_open_read() {
    let (mut library, _, _) = twins();
    let path = PathBuf::from("/r/docs/n.md");
    let Some(Out::Open { ticket, .. }) = library.open(path.clone(), testing::now()) else {
        panic!("an open")
    };
    let read = Note::of(&path, "# N\nread\n", testing::clock().1);
    let opened = News::Opened {
        ticket,
        path: path.clone(),
        read: Some(Box::new(read)),
        kept: None,
        refused: None,
    };
    let _ = told(&mut library, opened, Vec::new());
    assert_eq!(library.body_of(&path), Some("# N\nread\n"));
}

// COMP-6, DOC-27: the answer of the open of a large document is the message of an open with the
// answer of a large document: it shows from its windows.
#[test]
fn the_library_takes_the_open_of_a_large_document() {
    let (mut library, _, _) = twins();
    let path = PathBuf::from("/r/docs/big.md");
    let Some(Out::Open { ticket, .. }) = library.open(path.clone(), testing::now()) else {
        panic!("an open")
    };
    let (budget, height) = (1_000, 40);
    let large = News::LargeOpened {
        ticket,
        path: path.clone(),
        budget,
        height,
    };
    let outs = told(&mut library, large, Vec::new());
    let shown = Out::Large {
        path,
        budget,
        height,
    };
    assert!(outs.contains(&shown), "{outs:?}");
}

// COMP-6: each other news is the message of the same name; only a load reads the paths that wait.
#[test]
fn the_library_takes_any_other_news_as_its_message() {
    let (mut news, mut msg, ticket) = twins();
    let failed = News::LoadFailed {
        ticket,
        error: "gone".to_string(),
    };
    let outs = told(&mut news, failed, vec![PathBuf::from("/r/docs/w.md")]);
    let want = msg.update(
        Msg::LoadFailed {
            ticket,
            error: "gone".to_string(),
        },
        times::now(),
    );
    assert_eq!(outs, want);
    let outs = told(&mut news, News::Sync(Some("pull".into())), Vec::new());
    assert_eq!(
        outs,
        msg.update(Msg::Sync(Some("pull".into())), times::now())
    );
}
