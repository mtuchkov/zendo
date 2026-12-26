//! The model of the comments of documentation (FILES-120, FILES-124).
use super::{Comments, Msg, Out, PathBuf, Seen, Text};

fn seen(version: u64, served: bool, ready: bool, has: Option<u64>) -> Seen {
    Seen {
        doc: Some((PathBuf::from("/r/src/store.rs"), version)),
        served,
        ready,
        has,
        shows: has.is_some(),
    }
}

fn text(version: u64) -> Text {
    (PathBuf::from("/r/src/store.rs"), version)
}

// FILES-120: the places come from the server only, once for each text, and not while it reads the
// code.
#[test]
fn a_text_is_asked_once_while_the_server_is_ready() {
    let mut c = Comments::default();
    assert_eq!(
        c.update(Msg::Follow(seen(1, true, false, None))),
        Out::Done,
        "the server reads the code"
    );
    assert_eq!(
        c.update(Msg::Follow(seen(1, true, true, None))),
        Out::Ask(text(1))
    );
    c.update(Msg::Asked(text(1)));
    assert_eq!(
        c.update(Msg::Follow(seen(1, true, true, None))),
        Out::Done,
        "asked once"
    );
    assert_eq!(
        c.update(Msg::Follow(seen(1, true, true, Some(1)))),
        Out::Done,
        "the document has them"
    );
}

// FILES-120, FILES-124: a new text of the file is asked for again; write mode asks for nothing.
#[test]
fn a_new_text_is_asked_for_again() {
    let mut c = Comments::default();
    c.update(Msg::Asked(text(1)));
    assert_eq!(
        c.update(Msg::Follow(Seen::default())),
        Out::Done,
        "write mode"
    );
    assert_eq!(
        c.update(Msg::Follow(seen(2, true, true, Some(1)))),
        Out::Ask(text(2))
    );
}

// FILES-120: while the server of the file does not run, its comments show as they are; another
// document, or a new start of the server, asks again.
#[test]
fn with_the_server_off_the_comments_clear() {
    let mut c = Comments::default();
    c.update(Msg::Asked(text(1)));
    assert_eq!(
        c.update(Msg::Follow(seen(1, false, false, Some(1)))),
        Out::Clear(PathBuf::from("/r/src/store.rs"))
    );
    assert_eq!(
        c.update(Msg::Follow(seen(1, false, false, None))),
        Out::Done,
        "nothing shows"
    );
    assert_eq!(
        c.update(Msg::Follow(seen(1, true, true, None))),
        Out::Ask(text(1)),
        "the server is back"
    );
    c.update(Msg::Asked(text(1)));
    let other = Seen {
        doc: Some((PathBuf::from("/r/src/main.rs"), 1)),
        served: true,
        ready: true,
        ..Seen::default()
    };
    assert_eq!(
        c.update(Msg::Follow(other)),
        Out::Ask((PathBuf::from("/r/src/main.rs"), 1))
    );
}

// FILES-120: after an error of the server the text is asked again, once.
#[test]
fn a_text_is_asked_again_once_after_an_error() {
    let mut c = Comments::default();
    c.update(Msg::Asked(text(1)));
    assert_eq!(
        c.update(Msg::Answer {
            lines: None,
            held: Some(text(1))
        }),
        Out::Done,
        "an error"
    );
    assert_eq!(
        c.update(Msg::Follow(seen(1, true, true, None))),
        Out::Ask(text(1)),
        "again after the error"
    );
    c.update(Msg::Asked(text(1)));
    assert_eq!(
        c.update(Msg::Answer {
            lines: None,
            held: Some(text(1))
        }),
        Out::Done,
        "an error"
    );
    assert_eq!(
        c.update(Msg::Follow(seen(1, true, true, None))),
        Out::Done,
        "once"
    );
    assert_eq!(
        c.update(Msg::Follow(seen(2, true, true, None))),
        Out::Ask(text(2)),
        "a new text"
    );
}

// FILES-119: the lines of the answer go to the document only for the text that the server was
// asked for, while the note pane holds it; an answer with no request gives nothing.
#[test]
fn the_answer_goes_to_the_text_that_was_asked_for_while_it_shows() {
    let mut c = Comments::default();
    let answer = |held| Msg::Answer {
        lines: Some(vec![0..2, 4..5]),
        held,
    };
    assert_eq!(
        c.update(answer(Some(text(1)))),
        Out::Done,
        "no request went"
    );
    c.update(Msg::Asked(text(1)));
    assert_eq!(
        c.update(answer(Some(text(2)))),
        Out::Done,
        "the note pane holds another text"
    );
    assert_eq!(
        c.update(answer(None)),
        Out::Done,
        "the note pane holds no text"
    );
    assert_eq!(
        c.update(answer(Some(text(1)))),
        Out::Give(text(1), vec![0..2, 4..5])
    );
}
