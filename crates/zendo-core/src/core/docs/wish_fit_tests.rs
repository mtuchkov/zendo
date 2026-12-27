//! The fit of the rows that the root asks of the docs group, which the group decides with its own
//! facts (ADR 0048, rule 2; COMP-4): a model and a message, and its model and its out-messages.
use super::Fit;
use crate::core::docs::navigation::{self, library};
use crate::core::docs::{Docs, Msg, Out, Wish};
use crate::core::shared::edit_mode::Mode;
use crate::core::shared::note::Note;
use crate::core::shared::read_place::Pass;
use crate::core::times;
use std::path::{Path, PathBuf};
use zendo_test_support::testing;

/// The group of the repository `/r`.
fn group() -> Docs {
    Docs::of("/r".into(), "/r/docs/notes".into(), times::now())
}

/// The fit `fit` at the time of the tests.
fn fit(d: &mut Docs, fit: Fit) -> Vec<Out> {
    d.update(Msg::Wish(Wish::Fit(fit)), times::now())
}

/// The group whose library loaded the note `/r/docs/notes/a.md`, its open document.
fn with_note(body: &str) -> Docs {
    use crate::core::docs::Cmd;
    let mut d = group();
    let reload = Msg::Navigation(navigation::Msg::Library(library::Msg::Reload));
    let ticket = d
        .update(reload, times::now())
        .into_iter()
        .find_map(|o| match o {
            Out::Do(Cmd::Library(library::Cmd::LoadNotes { ticket, .. })) => Some(ticket),
            _ => None,
        });
    let note = Note::of(
        Path::new("/r/docs/notes/a.md"),
        body.to_string(),
        testing::clock().1,
    );
    let loaded = library::Msg::Loaded {
        ticket: ticket.expect("a load"),
        notes: vec![note],
        gone: vec![],
        waiting: vec![],
        busy: vec![],
        held: None,
    };
    d.update(
        Msg::Navigation(navigation::Msg::Library(loaded)),
        times::now(),
    );
    d
}

/// A read of the rows `0..10` of the open document under the key `key`.
fn read(key: u64) -> Fit {
    Fit::Read {
        key,
        head: vec!["A".into()],
        width: 40,
        rows: 0..10,
        stamp: 1,
        plain_past: u64::MAX,
    }
}

/// Write mode of the pass in front, under the key 7, with the cursor line `live`.
fn written(live: (usize, bool)) -> Fit {
    Fit::Written {
        pass: Pass::Front,
        key: 7,
        width: 40,
        height: 10,
        margin: 2,
        live,
        plain_past: u64::MAX,
    }
}

// DOC-1: the note pane holds the open document of the library, once: a second fit holds nothing.
#[test]
fn the_note_pane_holds_the_open_document_once() {
    let mut d = with_note("# A\nbody\n");
    let path = PathBuf::from("/r/docs/notes/a.md");
    assert_eq!(d.held_version(), None, "nothing held before the fit");
    fit(&mut d, Fit::Hold);
    assert_eq!(d.held_version().map(|(p, _)| p), Some(path.as_path()));
    assert_eq!(d.held_text().as_deref(), Some("# A\nbody"));
    let version = d.held_version().map(|(_, v)| v);
    assert!(fit(&mut d, Fit::Hold).is_empty(), "held already");
    assert_eq!(d.held_version().map(|(_, v)| v), version);
}

// DOC-1: with no open document the note pane holds nothing, and read mode renders nothing.
#[test]
fn with_no_open_document_the_fit_makes_no_rows() {
    let mut d = group();
    assert!(fit(&mut d, Fit::Hold).is_empty());
    assert!(fit(&mut d, read(5)).is_empty());
    assert_eq!(d.read_document_key(), None);
}

// DOC-10, D22-3: read mode renders the rows of the open document under the key that the plan of
// the screen gives, also from the text that the note pane holds.
#[test]
fn read_mode_renders_the_rows_of_the_key_of_the_plan() {
    let mut d = with_note("# A\nbody\n");
    fit(&mut d, read(5));
    assert_eq!(d.read_document_key(), Some(5));
    fit(&mut d, Fit::Hold);
    fit(&mut d, read(6));
    assert_eq!(d.read_document_key(), Some(6), "from the held text");
}

// DOC-7, MODEL-7, DOC-25: write mode renders its rows under the key of the plan with the cursor
// line live; the same line asks for nothing, another line moves the live block.
#[test]
fn write_mode_renders_its_rows_and_follows_the_cursor_line() {
    let mut d = group();
    let at = times::now();
    d.update(
        Msg::editor_start_on("a\nb\nc".into(), "/r/docs/a.md".into()),
        at,
    );
    d.update(Msg::editor_mode(Mode::Write), at);
    assert_eq!(d.written_live_in(Pass::Front, 7), None, "no rows yet");
    fit(&mut d, written((0, true)));
    assert_eq!(d.written_live_in(Pass::Front, 7), Some(Some((0, true))));
    assert!(fit(&mut d, written((0, true))).is_empty(), "the same line");
    fit(&mut d, written((1, true)));
    assert_eq!(d.written_live_in(Pass::Front, 7), Some(Some((1, true))));
}

// DOC-10, DOC-25: the window of a screen of 8 rows at the top: the screen and its margin.
#[test]
fn the_window_is_the_screen_with_a_screen_above_and_the_margin() {
    let d = group();
    assert_eq!(d.window_in(Pass::Front, 8, 2), 0..10);
}

// DOC-1, DOC-9: at the answer of an open the note pane holds the open document, but not in write
// mode.
#[test]
fn an_open_holds_the_document_unless_write_mode_is_on() {
    let mut d = with_note("# A\nbody\n");
    d.update(Msg::editor_mode(Mode::Write), times::now());
    assert!(d.writing(), "write mode");
    assert!(fit(&mut d, Fit::HoldRead).is_empty());
    assert_eq!(d.held_version(), None, "write mode holds nothing");
    let mut d = with_note("# A\nbody\n");
    fit(&mut d, Fit::HoldRead);
    let path = PathBuf::from("/r/docs/notes/a.md");
    assert_eq!(d.held_version().map(|(p, _)| p), Some(path.as_path()));
}
