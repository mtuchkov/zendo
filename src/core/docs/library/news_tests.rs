//! The library alone takes the news of the runtime (COMP-4, COMP-6): a model and a news, and its
//! outs, with no other component.
use crate::core::docs::library::{Answer, Library, Msg, News, Out};
use crate::core::shared::Ticket;
use crate::testing;
use crate::text::markdown::Kept;
use std::path::PathBuf;

/// Two blank libraries that wait for the same load, and its ticket.
fn twins() -> (Library, Library, Ticket) {
    let blank = || {
        Library::blank(
            PathBuf::from("/r"),
            PathBuf::from("/r/docs"),
            testing::now(),
        )
    };
    let (mut a, mut b) = (blank(), blank());
    let Out::Load { ticket, .. } = a.reload() else {
        panic!("no load asked")
    };
    let _ = b.reload();
    (a, b, ticket)
}

// COMP-6, ADR 0048: the library takes a news in its own update; the documents of a load are its
// message, with the paths whose write waits and the reads that a second zendo held as the paths
// that the load leaves out.
#[test]
fn the_library_takes_a_load_with_the_paths_that_wait() {
    let (mut news, mut msg, ticket) = twins();
    let (busy, waits) = (PathBuf::from("/r/docs/b.md"), PathBuf::from("/r/docs/w.md"));
    let loaded = News::Loaded {
        ticket,
        notes: Vec::new(),
        gone: Vec::new(),
        busy: vec![busy.clone()],
    };
    let waiting = vec![waits.clone()];
    let outs = news.update(
        Msg::News {
            news: loaded,
            waiting,
        },
        testing::now(),
    );
    let want = msg.update(
        Msg::Loaded {
            ticket,
            notes: Vec::new(),
            gone: Vec::new(),
            waiting: vec![waits, busy.clone()],
            busy: vec![busy],
        },
        testing::now(),
    );
    assert_eq!(outs, want);
    assert_eq!(news.waiting_load(), msg.waiting_load());
}

// COMP-6, DOC-9: the answer of an open is the message of an open with its answer, a refusal too;
// the blocks of its body are for the editor, and only an open gives them.
#[test]
fn the_library_takes_an_open_and_gives_back_its_blocks() {
    let (mut news, mut msg, _) = twins();
    let path = PathBuf::from("/r/docs/a.md");
    let mut opened = News::Opened {
        ticket: 7,
        path: path.clone(),
        read: None,
        kept: Some(Box::new(Kept::new(true))),
        refused: Some("locked".to_string()),
    };
    let blocks = opened.take_blocks().map(|(at, _)| at);
    assert_eq!(blocks, Some(path.clone()));
    assert!(opened.take_blocks().is_none(), "the blocks are taken once");
    let waiting = Vec::new();
    let outs = news.update(
        Msg::News {
            news: opened,
            waiting,
        },
        testing::now(),
    );
    let want = msg.update(
        Msg::Opened {
            ticket: 7,
            path,
            read: None,
            answer: Answer::Refused("locked".to_string()),
        },
        testing::now(),
    );
    assert_eq!(outs, want);
    assert!(News::Sync(None).take_blocks().is_none());
}

// COMP-6: each other news is the message of the same name; only a load reads the paths that wait.
#[test]
fn the_library_takes_any_other_news_as_its_message() {
    let (mut news, mut msg, ticket) = twins();
    let failed = News::LoadFailed {
        ticket,
        error: "gone".to_string(),
    };
    let waiting = vec![PathBuf::from("/r/docs/w.md")];
    let outs = news.update(
        Msg::News {
            news: failed,
            waiting,
        },
        testing::now(),
    );
    let want = msg.update(
        Msg::LoadFailed {
            ticket,
            error: "gone".to_string(),
        },
        testing::now(),
    );
    assert_eq!(outs, want);
    let sync = News::Sync(Some("pull".into()));
    let outs = news.update(
        Msg::News {
            news: sync,
            waiting: Vec::new(),
        },
        testing::now(),
    );
    assert_eq!(
        outs,
        msg.update(Msg::Sync(Some("pull".into())), testing::now())
    );
}
