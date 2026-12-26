use super::{Kind, Landed, Msg, Nav, Out, PathBuf, hover, occ};
use crate::core::shared::Focus;
use crate::core::shared::lsp::client::{Access, Occurrence};
use crate::core::shared::nav::{At, Here, Mark, Name, Spot};
use crate::testing::call_item;
use crate::text::ink;
use std::path::Path;
use std::time::Instant;
use zendo_test_support::testing as support;

fn here(doc: &str) -> Spot {
    Spot {
        session: 0,
        doc: Some(PathBuf::from(doc)),
        writes: false,
        float: false,
        find: false,
        focus: Focus::Note,
        version: None,
    }
}

/// The user asks the calls of the name with the chars `range` of the line `line` of `path`.
fn call(path: &str, line: usize, range: (usize, usize)) -> Msg {
    Msg::Call(PathBuf::from(path), line, range)
}

// NAV-7: the answer of a request counts only where the user asked it; a new request takes the
// place of the one that waits, and a cancel ends it.
#[test]
fn an_answer_counts_only_where_the_request_was_asked() {
    let mut nav = Nav::default();
    nav.update(Msg::Ask(Kind::Definition, "Store".into()), &here("a.rs"));
    assert_eq!(
        nav.update(Msg::Answer, &here("b.rs")),
        Out::Counts(None),
        "the user went to another document"
    );
    assert_eq!(nav.waits(), None, "the request waits no more");
    nav.update(Msg::Ask(Kind::Definition, "Store".into()), &here("a.rs"));
    nav.update(Msg::Ask(Kind::References, "x".into()), &here("a.rs"));
    assert_eq!(
        nav.update(Msg::Answer, &here("a.rs")),
        Out::Counts(Some((Kind::References, "x".into())))
    );
    nav.update(Msg::Ask(Kind::Definition, "Store".into()), &here("a.rs"));
    assert_eq!(nav.update(Msg::Cancel, &here("a.rs")), Out::Cancelled(true));
    assert_eq!(
        nav.update(Msg::Cancel, &here("a.rs")),
        Out::Cancelled(false)
    );
    assert_eq!(
        nav.update(Msg::Answer, &here("a.rs")),
        Out::Counts(None),
        "a cancelled request has no answer"
    );
}

// NAV-7: the request that waits ends when the document, the mode, the float, the focus or the text
// of write mode changes; it stays while nothing changes.
#[test]
fn a_change_of_the_mode_the_float_the_focus_or_the_text_ends_the_request() {
    let changes = [
        here("b.rs"),
        Spot {
            writes: true,
            ..here("a.rs")
        },
        Spot {
            float: true,
            writes: true,
            ..here("a.rs")
        },
        Spot {
            focus: Focus::Claude,
            ..here("a.rs")
        },
        Spot {
            session: 1,
            ..here("a.rs")
        },
        Spot {
            find: true,
            ..here("a.rs")
        },
    ];
    for there in changes {
        let mut nav = Nav::default();
        nav.update(Msg::Ask(Kind::Definition, "Store".into()), &here("a.rs"));
        assert_eq!(
            nav.update(Msg::Follow, &here("a.rs")),
            Out::Cancelled(false)
        );
        assert_eq!(
            nav.update(Msg::Follow, &there),
            Out::Cancelled(true),
            "{there:?}"
        );
        assert_eq!(nav.waits(), None);
    }
    // An edit in write mode: a new version of the text.
    let (before, after) = (
        Spot {
            writes: true,
            version: Some(7),
            ..here("a.rs")
        },
        Spot {
            writes: true,
            version: Some(8),
            ..here("a.rs")
        },
    );
    let mut nav = Nav::default();
    nav.update(Msg::Ask(Kind::Definition, "Store".into()), &before);
    assert_eq!(nav.update(Msg::Follow, &before), Out::Cancelled(false));
    assert_eq!(
        nav.update(Msg::Follow, &after),
        Out::Cancelled(true),
        "an edit"
    );
}

// NAV-33: the place where a call opened stays until the next place opens.
#[test]
fn the_place_of_a_call_stays_until_the_next_place() {
    let mut nav = Nav::default();
    let item = call_item("open");
    let landed = Landed {
        path: PathBuf::from("/r/src/a.rs"),
        line: 3,
        column: 4,
        version: None,
        name: "open".into(),
        item,
    };
    nav.update(Msg::Landed(Some(landed.clone())), &here("a.rs"));
    nav.update(Msg::Follow, &here("b.rs"));
    let called = Some((landed.name.clone(), landed.item.clone()));
    assert_eq!(
        nav.update(call("/r/src/a.rs", 3, (4, 8)), &here("a.rs")),
        Out::Call(called),
        "a move keeps it: the cursor tells where it is"
    );
    nav.update(Msg::Landed(None), &here("a.rs"));
    assert_eq!(
        nav.update(call("/r/src/a.rs", 3, (4, 8)), &here("a.rs")),
        Out::Call(None)
    );
}

// NAV-33: the place of a call counts for the name of the call, in the text where it opened: an edit
// of its file, or another name, asks the name under the cursor.
#[test]
fn the_place_of_a_call_counts_for_its_name_in_its_text() {
    let mut nav = Nav::default();
    let item = call_item("open");
    let landed = Landed {
        path: PathBuf::from("/r/src/a.rs"),
        line: 3,
        column: 4,
        version: None,
        name: "open".into(),
        item,
    };
    nav.update(Msg::Landed(Some(landed.clone())), &here("a.rs"));
    let on = |nav: &mut Nav, path: &str, line: usize, range: (usize, usize)| {
        nav.update(call(path, line, range), &here("a.rs")) != Out::Call(None)
    };
    assert!(on(&mut nav, "/r/src/a.rs", 3, (4, 8)) && on(&mut nav, "/r/src/a.rs", 3, (2, 5)));
    assert!(
        !on(&mut nav, "/r/src/a.rs", 3, (9, 12)),
        "another name of the line"
    );
    assert!(!on(&mut nav, "/r/src/a.rs", 4, (4, 8)) && !on(&mut nav, "/r/src/b.rs", 3, (4, 8)));
    nav.update(
        Msg::Text(Some((PathBuf::from("/r/src/b.rs"), 1))),
        &here("a.rs"),
    );
    nav.update(
        Msg::Text(Some((PathBuf::from("/r/src/a.rs"), 7))),
        &here("a.rs"),
    );
    let called = Some((landed.name.clone(), landed.item.clone()));
    assert_eq!(
        nav.update(call("/r/src/a.rs", 3, (4, 8)), &here("a.rs")),
        Out::Call(called),
        "the text where it opened"
    );
    nav.update(
        Msg::Text(Some((PathBuf::from("/r/src/a.rs"), 7))),
        &here("a.rs"),
    );
    assert!(on(&mut nav, "/r/src/a.rs", 3, (4, 8)));
    nav.update(
        Msg::Text(Some((PathBuf::from("/r/src/a.rs"), 8))),
        &here("a.rs"),
    );
    assert!(!on(&mut nav, "/r/src/a.rs", 3, (4, 8)), "an edit ends it");
}

/// A hover of two rows and nine columns answers for the name at line 3 of `/r/src/a.rs`.
fn show_a_hover(nav: &mut Nav) {
    let at = Here {
        spot: here("/r/src/a.rs"),
        scroll: 0,
        width: 80,
    };
    let name = Name {
        line: 3,
        from: 4,
        to: 8,
        row: 5,
        x: 6,
    };
    nav.update(
        Msg::Hover(hover::Msg::Asked {
            name,
            pointer: false,
            at: at.clone(),
        }),
        &at.spot,
    );
    nav.update(
        Msg::Hover(hover::Msg::Answer(
            Some((vec![ink::Row::default(); 2], 9)),
            at.clone(),
        )),
        &at.spot,
    );
}

/// The name at line 3 of `/r/src/a.rs` rests under the cursor, and a written occurrence at line 7
/// answers.
fn show_an_occurrence(nav: &mut Nav, t0: Instant) {
    let on = At {
        doc: PathBuf::from("/r/src/a.rs"),
        version: 1,
        line: 3,
        from: 4,
        to: 8,
    };
    nav.update(
        Msg::Occ(occ::Msg::Looked {
            seen: None,
            on: Some(on.clone()),
            now: t0,
            ready: true,
        }),
        &here("a.rs"),
    );
    nav.update(
        Msg::Occ(occ::Msg::Looked {
            seen: None,
            on: Some(on),
            now: t0 + occ::REST,
            ready: true,
        }),
        &here("a.rs"),
    );
    let other = Occurrence {
        line: 7,
        from: 1,
        to: 5,
        access: Access::Write,
    };
    nav.update(Msg::Occ(occ::Msg::Answer(vec![other])), &here("a.rs"));
}

// VIEW-1, NAV-11, NAV-28: the view gives what the screen draws: the hover that shows, and the marks
// of the occurrences in the text of the note pane, none in another text.
#[test]
fn the_view_gives_the_hover_and_the_marks_of_the_text_that_shows() {
    let (mut nav, t0) = (Nav::default(), support::now());
    let text = Some((Path::new("/r/src/a.rs"), 1));
    let view = nav.view(text);
    assert!(
        view.hover.is_none() && view.marks.is_empty(),
        "nothing shows"
    );
    show_a_hover(&mut nav);
    show_an_occurrence(&mut nav, t0);
    let view = nav.view(text);
    assert_eq!(
        view.hover.map(|h| (h.row, h.x, h.width, h.rows.len())),
        Some((5, 6, 9, 2)),
        "the hover under its name"
    );
    assert_eq!(
        view.marks,
        [Mark {
            line: 7,
            from: 1,
            to: 5,
            writes: true
        }],
        "the other occurrence, written there"
    );
    assert!(
        nav.view(Some((Path::new("/r/src/a.rs"), 2)))
            .marks
            .is_empty(),
        "an edit: another text"
    );
}
