use super::{Duration, Instant, Msg, Occ, Occurrence, Out, PathBuf, REST, Seen};
use crate::core::shared::lsp::client::Access;
use crate::core::shared::nav::{At, Mark, OccView};
use std::path::Path;
use zendo_test_support::testing;

fn at(line: usize, from: usize) -> At {
    At {
        doc: PathBuf::from("/r/src/main.rs"),
        version: 1,
        line,
        from,
        to: from + 1,
    }
}

fn occ(line: usize, from: usize, access: Access) -> Occurrence {
    Occurrence {
        line,
        from,
        to: from + 1,
        access,
    }
}

fn mark(line: usize, from: usize, writes: bool) -> Mark {
    Mark {
        line,
        from,
        to: from + 1,
        writes,
    }
}

/// The text of the note pane: the document of `at` in the version `version`.
fn text(version: u64) -> Option<(&'static Path, u64)> {
    Some((Path::new("/r/src/main.rs"), version))
}

fn cursor(o: &mut Occ, on: Option<At>, now: Instant, ready: bool) -> Out {
    o.update(Msg::Looked {
        seen: None,
        on,
        now,
        ready,
    })
}

// NAV-28: the cursor rests on a name for 300 ms, then its occurrences are asked once; the answer
// shows each other occurrence, not the one under the cursor.
#[test]
fn a_rest_of_300_ms_asks_once_and_shows_the_other_occurrences() {
    let (mut o, t0) = (Occ::default(), testing::now());
    assert_eq!(cursor(&mut o, Some(at(0, 4)), t0, true), Out::Done);
    assert_eq!(o.due_at(), Some(t0 + REST));
    assert_eq!(
        cursor(
            &mut o,
            Some(at(0, 4)),
            t0 + Duration::from_millis(299),
            true
        ),
        Out::Done,
        "the pause is not over"
    );
    assert_eq!(
        cursor(&mut o, Some(at(0, 4)), t0 + REST, true),
        Out::Ask(at(0, 4))
    );
    assert_eq!(
        cursor(&mut o, Some(at(0, 4)), t0 + REST * 2, true),
        Out::Done,
        "once"
    );
    assert_eq!(o.due_at(), None, "no wake while the request waits");
    o.update(Msg::Answer(vec![
        occ(0, 4, Access::Write),
        occ(0, 11, Access::Write),
        occ(0, 22, Access::Read),
    ]));
    assert_eq!(
        o.view(text(1)).marks,
        [mark(0, 11, true), mark(0, 22, false)],
        "a write has its own background"
    );
}

// NAV-28: a move of the cursor off the name, or an edit, takes the backgrounds away and cancels
// the request that went; a name with no other occurrence shows nothing.
#[test]
fn a_move_or_an_edit_takes_the_occurrences_away() {
    let (mut o, t0) = (Occ::default(), testing::now());
    cursor(&mut o, Some(at(0, 4)), t0, true);
    cursor(&mut o, Some(at(0, 4)), t0 + REST, true);
    o.update(Msg::Answer(vec![occ(0, 11, Access::Read)]));
    assert!(!o.view(text(1)).marks.is_empty());
    assert_eq!(
        cursor(
            &mut o,
            Some(At {
                version: 2,
                ..at(0, 4)
            }),
            t0 + REST * 2,
            true
        ),
        Out::Done,
        "an edit: the answer came already"
    );
    assert!(o.view(text(1)).marks.is_empty());
    cursor(&mut o, Some(at(0, 4)), t0 + REST * 4, true);
    assert_eq!(
        cursor(&mut o, Some(at(0, 4)), t0 + REST * 5, true),
        Out::Ask(at(0, 4))
    );
    assert_eq!(
        cursor(&mut o, None, t0 + REST * 6, true),
        Out::Cancelled,
        "the cursor left the name while the request waited"
    );
    assert!(o.view(text(1)).marks.is_empty() && o.due_at().is_none());
    cursor(&mut o, Some(at(1, 0)), t0, true);
    cursor(&mut o, Some(at(1, 0)), t0 + REST, true);
    o.update(Msg::Answer(vec![occ(1, 0, Access::Read)]));
    assert!(
        o.view(text(1)).marks.is_empty(),
        "only the name under the cursor"
    );
}

// NAV-31: while the server reads the code nothing shows, and the pause asks once it is ready; an
// answer for a request that is not wanted shows nothing.
#[test]
fn nothing_shows_while_the_server_reads_the_code() {
    let (mut o, t0) = (Occ::default(), testing::now());
    cursor(&mut o, Some(at(0, 4)), t0, false);
    assert_eq!(
        cursor(&mut o, Some(at(0, 4)), t0 + REST, false),
        Out::Done,
        "no request while it reads"
    );
    o.update(Msg::Answer(vec![occ(0, 11, Access::Read)]));
    assert!(
        o.view(text(1)).marks.is_empty(),
        "no request went: the answer is not wanted"
    );
    assert_eq!(
        cursor(&mut o, Some(at(0, 4)), t0 + REST * 2, true),
        Out::Ask(at(0, 4))
    );
    o.update(Msg::Answer(vec![occ(0, 11, Access::Read)]));
    assert!(!o.view(text(1)).marks.is_empty());
    cursor(&mut o, Some(at(0, 4)), t0 + REST * 3, false);
    assert!(
        o.view(text(1)).marks.is_empty(),
        "the server reads the code again"
    );
    assert_eq!(
        cursor(&mut o, Some(at(0, 4)), t0 + REST * 3, true),
        Out::Ask(at(0, 4)),
        "asked again once it is ready"
    );
}

// NAV-28: while the cursor is seen the same, its name is known, and the parent does not look for it
// again; a cursor seen anew asks the parent to look for the name under it.
#[test]
fn the_name_of_a_cursor_seen_the_same_is_known() {
    let (mut o, t0) = (Occ::default(), testing::now());
    let seen: Seen = (PathBuf::from("/r/src/main.rs"), 1, false, (3, 4));
    let look = |o: &mut Occ, seen: &Seen, now| {
        o.update(Msg::Seen {
            seen: Some(seen.clone()),
            now,
            ready: true,
        })
    };
    assert_eq!(look(&mut o, &seen, t0), Out::Look, "a cursor seen anew");
    o.update(Msg::Looked {
        seen: Some(seen.clone()),
        on: Some(at(0, 4)),
        now: t0,
        ready: true,
    });
    assert_eq!(
        look(&mut o, &seen, t0),
        Out::Done,
        "known: the cursor is seen the same"
    );
    assert_eq!(
        look(&mut o, &seen, t0 + REST),
        Out::Ask(at(0, 4)),
        "the known name rests under the cursor"
    );
    assert_eq!(
        look(
            &mut o,
            &(PathBuf::from("/r/src/main.rs"), 2, false, (3, 4)),
            t0
        ),
        Out::Look,
        "an edit"
    );
    assert_eq!(
        o.update(Msg::Seen {
            seen: None,
            now: t0,
            ready: true
        }),
        Out::Cancelled,
        "the occurrences do not apply"
    );
}

// NAV-28, NAV-31: the marks show only in the text that they came for: another version of the text,
// another document, or no document shows none.
#[test]
fn the_marks_show_only_in_the_text_that_they_came_for() {
    let (mut o, t0) = (Occ::default(), testing::now());
    cursor(&mut o, Some(at(0, 4)), t0, true);
    cursor(&mut o, Some(at(0, 4)), t0 + REST, true);
    o.update(Msg::Answer(vec![occ(0, 11, Access::Read)]));
    assert_eq!(o.view(text(1)).marks, [mark(0, 11, false)]);
    assert!(
        o.view(text(2)).marks.is_empty(),
        "another version of the text"
    );
    assert!(
        o.view(Some((Path::new("/r/src/lib.rs"), 1)))
            .marks
            .is_empty(),
        "another document"
    );
    assert!(o.view(None).marks.is_empty(), "no document");
}

// NAV-28, NAV-31, VIEW-1: the view of the occurrences gives the marks that show in the text of the
// note pane, and none in another text or another version.
#[test]
fn the_view_gives_the_marks_of_the_text_of_the_note_pane() {
    let (mut o, t0) = (Occ::default(), testing::now());
    assert_eq!(o.view(text(1)), OccView { marks: &[] });
    cursor(&mut o, Some(at(0, 4)), t0, true);
    cursor(&mut o, Some(at(0, 4)), t0 + REST, true);
    o.update(Msg::Answer(vec![occ(0, 11, Access::Read)]));
    assert_eq!(
        o.view(text(1)),
        OccView {
            marks: &[mark(0, 11, false)]
        }
    );
    assert_eq!(o.view(text(2)).marks, [], "another version");
    assert_eq!(o.view(None).marks, [], "no text");
}
