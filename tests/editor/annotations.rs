//! The annotations of a document (docs/zendo/internals/document/annotations.md): rows with no
//! source in the geometry of the model, which a source of annotations fills. No real source runs
//! yet: the fake source of these tests answers the ask of the core with a message.

use crate::common;
use common::{app, ctrl, draw, key, repo};
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;
use zendo::core::app::query;
use zendo::core::app::{Cmd, Focus, Msg, Pointed, Target, Under};
use zendo::core::docs;
use zendo::core::docs::Cmd as DocsCmd;
use zendo::core::docs::Geometry;
use zendo::core::screen::copies;
use zendo::core::shared::Ticket;
use zendo::core::shared::editor_io::{Annotated, News as EditorNews};
use zendo::core::shared::read_place::Pass;
use zendo::keys::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use zendo::runtime::Driver;
use zendo::runtime::platform::clock;
use zendo::text::ink::{Ink, Row};
use zendo::text::markdown::Annotation;
use zendo::text::select::Region;

/// A code file with three methods, at the lines `METHODS`.
const THREE: &str = "impl S {\n    fn one() {\n        1\n    }\n    fn two() {\n        2\n    }\n    fn three() {\n        3\n    }\n}\n";
const METHODS: [usize; 3] = [1, 4, 7];
const FILE: &str = "src/three.rs";

/// The app on the code file `text`, read mode in the note pane, with no frame drawn.
fn opened(name: &str, text: &str) -> (PathBuf, Driver) {
    let root = repo(name, &[(FILE, text)]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 100,
        height: 40,
    });
    a.open_file(root.join(FILE));
    a.tick();
    a.focus_on(Focus::Note);
    (root, a)
}

/// The geometry of the read view in the model.
fn shown(a: &Driver) -> Rc<Geometry> {
    common::shown(a, Pass::Front)
}

/// The core asks the source of annotations, with the places that the structure knows reserved:
/// a source line and its rows (DOC-20).
fn ask(a: &mut Driver, reserve: &[(usize, usize)]) {
    a.editor(docs::Msg::editor_ask_annotations(reserve.to_vec()));
}

/// The ticket and the version of the last ask of the source of annotations (DOC-24).
fn asked(a: &Driver, which: &str) -> (Ticket, u64) {
    query::docs(a).annotations_asked().expect(which)
}

/// The answer of a source of annotations, which the runtime gives to the docs group for the editor
/// (COMP-6).
fn annotated(answer: Box<Annotated>) -> Msg {
    Msg::docs(EditorNews::Annotated(answer))
}

/// The annotations of the source line, text and click message of each.
fn annotations(of: &[(usize, &str, u64)]) -> Vec<Annotation> {
    of.iter()
        .map(|&(line, text, click)| {
            Annotation::new(line, vec![Row::whole(text, Ink::default())], click)
        })
        .collect()
}

/// The fake source: the answer to the ask that waits, with the ticket and the version of the ask.
fn answer(a: &mut Driver, of: &[(usize, &str, u64)]) {
    let (ticket, version) = query::docs(a).annotations_asked().expect("the core asked");
    let path = query::docs(a)
        .document_path()
        .expect("the document")
        .to_path_buf();
    a.send(annotated(Box::new(Annotated {
        path,
        ticket,
        version,
        annotations: annotations(of),
    })));
}

/// The author row of each method.
const AUTHORS: [(usize, &str, u64); 3] = [
    (1, "Ann, 2 days ago", 1),
    (4, "Bob, a week ago", 2),
    (7, "Cy, today", 3),
];

/// The read cursor to the row `row` with keys: `g g`, then `j`.
fn cursor_to(a: &mut Driver, row: usize) {
    key(a, KeyCode::Char('g'));
    key(a, KeyCode::Char('g'));
    while query::docs(a).read_cursor().0 < row {
        key(a, KeyCode::Char('j'));
    }
    assert_eq!(query::docs(a).read_cursor().0, row, "the cursor on the row");
}

// DOC-19: an annotation is rows of the geometry of the model: a move of the cursor with no frame
// drawn counts the author row between the methods, and the cursor goes from the last row of a
// method to the first text row of the next.
#[tokio::test]
async fn an_annotation_has_rows_in_the_geometry() {
    let (root, mut a) = opened("annotations-rows", THREE);
    ask(&mut a, &[]);
    answer(&mut a, &AUTHORS);
    let g = shown(&a);
    let last_of_one = g.rows[METHODS[1] - 1];
    cursor_to(&mut a, last_of_one);
    key(&mut a, KeyCode::Char('j'));
    let g = shown(&a);
    assert_eq!(
        query::docs(&a).read_cursor().0,
        g.rows[METHODS[1]],
        "the first text row of the next method"
    );
    assert_eq!(
        g.rows[METHODS[1]] - g.rows[METHODS[1] - 1],
        2,
        "the layout counts the author row between them"
    );
    let author = g.rows[METHODS[1]] - 1;
    assert!(g.note[author], "the row between is an annotation");
    assert_eq!(g.text[author].trim_end(), "Bob, a week ago");
    assert_eq!(
        g.text.len(),
        g.head + THREE.lines().count() + 3,
        "the rows of the text and of the three annotations"
    );
    let _ = fs::remove_dir_all(&root);
}

// DOC-20: the structure reserves the author rows before the answer of the source: they are there
// and empty, and the answer fills them with no move of a text row, of the cursor or of the scroll.
#[tokio::test]
async fn a_reserved_annotation_moves_nothing() {
    let (root, mut a) = opened("annotations-reserved", THREE);
    ask(&mut a, &METHODS.map(|line| (line, 1)));
    let before = shown(&a);
    assert!(
        METHODS
            .iter()
            .all(|&line| before.note[before.rows[line] - 1]
                && before.text[before.rows[line] - 1].trim().is_empty()),
        "each author row is there, empty: {:#?}",
        before.text
    );
    cursor_to(&mut a, before.rows[METHODS[2]]);
    let (row, scroll) = (
        query::docs(&a).read_cursor().0,
        query::docs(&a).read_scroll(),
    );
    answer(&mut a, &AUTHORS);
    let after = shown(&a);
    assert_eq!(after.rows, before.rows, "each text row stays");
    assert_eq!(
        (
            query::docs(&a).read_cursor().0,
            query::docs(&a).read_scroll()
        ),
        (row, scroll),
        "the cursor and the scroll stay"
    );
    let authors: Vec<&str> = METHODS
        .iter()
        .map(|&line| after.text[after.rows[line] - 1].trim_end())
        .collect();
    assert_eq!(authors, ["Ann, 2 days ago", "Bob, a week ago", "Cy, today"]);
    let _ = fs::remove_dir_all(&root);
}

/// A code file of `n` lines.
fn long_code(n: usize) -> String {
    (0..n).map(|i| format!("let line_{i} = {i};\n")).collect()
}

// DOC-21: with no reserved space, the scroll holds to the text of the top row of the screen: an
// annotation above the screen moves nothing on it, and one on the screen moves the rows under it
// by its row, not the rows above it.
#[tokio::test]
async fn an_annotation_above_the_screen_moves_nothing() {
    let (root, mut a) = opened("annotations-scroll", &long_code(400));
    let head = shown(&a).head;
    a.reader(docs::Msg::read_set_place(head + 200, head + 210, 0));
    a.tick();
    let top = |a: &Driver| shown(a).text[query::docs(a).read_scroll()].clone();
    let (first, before) = (top(&a), shown(&a));
    assert_eq!(
        first, "let line_200 = 200;",
        "row 200 of the text at the top"
    );
    ask(&mut a, &[]);
    answer(&mut a, &[(50, "above the screen", 1)]);
    assert_eq!(
        top(&a),
        first,
        "an annotation above the screen moves nothing on it"
    );
    let scroll = query::docs(&a).read_scroll();
    let on_screen = |g: &Geometry, line: usize| g.rows[line] - scroll;
    let middle = shown(&a);
    ask(&mut a, &[]);
    answer(&mut a, &[(205, "on the screen", 2)]);
    let after = shown(&a);
    assert_eq!(top(&a), first, "the top row shows the same text");
    assert_eq!(
        on_screen(&after, 204),
        on_screen(&middle, 204),
        "a row above the annotation stays"
    );
    assert_eq!(
        on_screen(&after, 205),
        on_screen(&middle, 205) + 1,
        "the rows under it move by one row"
    );
    assert_eq!(
        before.rows[200] + 1,
        middle.rows[200],
        "the first annotation is a row of the geometry"
    );
    // D28-8: an annotation of the line of the top row comes above the screen: the top row keeps
    // its text.
    ask(&mut a, &[]);
    answer(&mut a, &[(200, "over the top row", 3)]);
    assert_eq!(
        top(&a),
        first,
        "an annotation of the top line moves the scroll with the text"
    );
    let _ = fs::remove_dir_all(&root);
}

// DOC-22: the cursor goes over each annotation and never into it: `j` and `k` through the file,
// a page and `G` stop on rows of text only.
#[tokio::test]
async fn the_cursor_goes_over_an_annotation() {
    let (root, mut a) = opened("annotations-cursor", THREE);
    ask(&mut a, &[]);
    answer(&mut a, &AUTHORS);
    let g = shown(&a);
    let mut seen = Vec::new();
    key(&mut a, KeyCode::Char('g'));
    key(&mut a, KeyCode::Char('g'));
    for _ in 0..g.text.len() {
        seen.push(query::docs(&a).read_cursor().0);
        key(&mut a, KeyCode::Char('j'));
    }
    assert!(
        seen.iter().all(|&row| !g.note[row]),
        "never on an annotation: {seen:?}"
    );
    let lines: Vec<usize> = (0..THREE.lines().count())
        .map(|line| g.rows[line])
        .collect();
    assert!(
        lines.iter().all(|row| seen.contains(row)),
        "each line of text on the way down: {seen:?}"
    );
    cursor_to(&mut a, g.rows[METHODS[1]]);
    key(&mut a, KeyCode::Char('k'));
    assert_eq!(
        query::docs(&a).read_cursor().0,
        g.rows[METHODS[1] - 1],
        "up over the author row"
    );
    key(&mut a, KeyCode::Char('G'));
    assert!(
        !g.note[query::docs(&a).read_cursor().0],
        "`G` on a row of text"
    );
    key(&mut a, KeyCode::PageUp);
    assert!(
        !g.note[query::docs(&a).read_cursor().0],
        "a page on a row of text"
    );
    let _ = fs::remove_dir_all(&root);
}

/// A click on the row `row` of the view of the note pane, at its first char.
fn click_on(a: &Driver, row: usize) -> Msg {
    let y = (row - query::docs(a).read_scroll()) as u16;
    let under = vec![
        Under {
            target: Target::Region(Region::Note),
            x: 0,
            y,
            width: 80,
            height: 30,
        },
        Under {
            target: Target::Pane(Focus::Note),
            x: 0,
            y,
            width: 80,
            height: 30,
        },
    ];
    Msg::Pointer(Pointed {
        kind: MouseEventKind::Down(MouseButton::Left),
        mods: KeyModifiers::NONE,
        under,
        moved: (0, 0),
    })
}

// DOC-22: a click on an annotation, or on a place that the structure reserved, keeps the cursor
// out of it; the message of the annotation goes up to the root with the click (DOC-23,
// `a_click_on_an_annotation_tells_its_message`), and no command goes to the runtime: no source
// of annotations runs.
#[tokio::test]
async fn a_click_on_an_annotation_keeps_the_cursor_out() {
    let (root, mut a) = opened("annotations-click", THREE);
    ask(&mut a, &[]);
    answer(&mut a, &AUTHORS);
    let author = shown(&a).rows[METHODS[1]] - 1;
    let before = query::docs(&a).read_cursor();
    let cmds = a.commands_of(click_on(&a, author), clock::now());
    assert!(
        !cmds
            .iter()
            .any(|c| matches!(c, Cmd::Docs(DocsCmd::Editor(_)))),
        "{cmds:?}"
    );
    assert_eq!(
        query::docs(&a).read_cursor(),
        before,
        "the cursor stays out of the annotation"
    );
    // A2: a place that the structure reserved, before its answer.
    ask(&mut a, &[(10, 1)]);
    let place = shown(&a).rows[10] - 1;
    a.commands_of(click_on(&a, place), clock::now());
    assert!(
        !shown(&a).note[query::docs(&a).read_cursor().0],
        "the cursor stays out of it"
    );
    let _ = fs::remove_dir_all(&root);
}

// DOC-24: `update` applies the data of annotations only with the ticket of the latest ask and the
// version of the text now: the answer of an older ask and the answer for an older text are
// dropped.
#[tokio::test]
async fn an_answer_of_an_old_ask_or_text_is_dropped() {
    let (root, mut a) = opened("annotations-ticket", THREE);
    let rows = |a: &Driver| shown(a).text.len();
    let plain = rows(&a);
    ask(&mut a, &[]);
    let old = asked(&a, "the first ask");
    ask(&mut a, &[]);
    let path = root.join(FILE);
    a.send(annotated(Box::new(Annotated {
        path: path.clone(),
        ticket: old.0,
        version: old.1,
        annotations: annotations(&AUTHORS),
    })));
    assert_eq!(rows(&a), plain, "the answer of an older ask is dropped");
    let (ticket, version) = asked(&a, "the second ask");
    // The file changes on disk, and the look of the library gives the note pane its new text.
    fs::write(&path, format!("// a new first line\n{THREE}")).unwrap();
    a.look();
    a.tick();
    let plain = rows(&a);
    a.send(annotated(Box::new(Annotated {
        path: path.clone(),
        ticket,
        version,
        annotations: annotations(&AUTHORS),
    })));
    assert_eq!(rows(&a), plain, "the answer for an older text is dropped");
    ask(&mut a, &[]);
    let (ticket, version) = asked(&a, "the third ask");
    let other = root.join("src/other.rs");
    a.send(annotated(Box::new(Annotated {
        path: other,
        ticket,
        version,
        annotations: annotations(&AUTHORS),
    })));
    assert_eq!(
        rows(&a),
        plain,
        "the answer for another file is dropped (D28-10)"
    );
    let latest = Annotated {
        path: path.clone(),
        ticket,
        version,
        annotations: annotations(&AUTHORS),
    };
    a.send(annotated(Box::new(latest.clone())));
    assert_eq!(
        rows(&a),
        plain + 3,
        "the answer of the latest ask for the text now applies"
    );
    a.send(annotated(Box::new(Annotated {
        annotations: annotations(&[(2, "again", 4)]),
        ..latest
    })));
    assert_eq!(rows(&a), plain + 3, "an answer applies once");
    assert!(
        query::docs(&a).annotations_asked().is_none(),
        "no ask waits"
    );
    let _ = fs::remove_dir_all(&root);
}

// DOC-19, VIEW-1: the view draws the rows of the annotations from the model, between the lines of
// the text.
#[tokio::test]
async fn the_view_draws_the_annotation_rows() {
    let (root, mut a) = opened("annotations-draw", THREE);
    ask(&mut a, &[]);
    answer(&mut a, &AUTHORS);
    let screen = draw(&mut a, 100, 40);
    let at = |text: &str| {
        screen
            .iter()
            .position(|row| row.contains(text))
            .unwrap_or_else(|| panic!("{text} on the screen: {screen:#?}"))
    };
    assert_eq!(
        at("Bob, a week ago") + 1,
        at("fn two()"),
        "the author row over its method"
    );
    assert_eq!(
        at("Ann, 2 days ago") + 1,
        at("fn one()"),
        "the author row of the first method"
    );
    assert_eq!(
        at("Cy, today") + 1,
        at("fn three()"),
        "the author row of the last method"
    );
    let _ = fs::remove_dir_all(&root);
}

// DOC-19: write mode shows no annotation, and read mode shows the annotations again: the default
// of the plan, while write mode has no rows of annotations.
#[tokio::test]
async fn write_mode_shows_no_annotation() {
    let (root, mut a) = opened("annotations-write", THREE);
    ask(&mut a, &[]);
    answer(&mut a, &AUTHORS);
    key(&mut a, KeyCode::Char('i'));
    let screen = draw(&mut a, 100, 40);
    assert!(
        !screen.iter().any(|row| row.contains("Bob, a week ago")),
        "no annotation in write mode: {screen:#?}"
    );
    let written = query::docs(&a)
        .written_kept_in(Pass::Front)
        .map(|k| k.totals().0);
    assert_eq!(
        written,
        Some(THREE.lines().count()),
        "the rows of write mode are the rows of the text"
    );
    key(&mut a, KeyCode::Esc);
    let screen = draw(&mut a, 100, 40);
    assert!(
        screen.iter().any(|row| row.contains("Bob, a week ago")),
        "the annotations in read mode again: {screen:#?}"
    );
    let _ = fs::remove_dir_all(&root);
}

/// Each annotation row of the read view, with the text of the line under its annotation.
fn over(a: &Driver) -> Vec<(String, String)> {
    let g = shown(a);
    let under = |row: usize| {
        (row..g.text.len())
            .find(|&r| !g.note[r])
            .map_or(String::new(), |r| g.text[r].trim().to_string())
    };
    (0..g.text.len())
        .filter(|&row| g.note[row])
        .map(|row| (g.text[row].trim().to_string(), under(row)))
        .collect()
}

/// The author rows `pairs`, each with the text of the line under it.
fn authors_over(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(author, line)| (author.to_string(), line.to_string()))
        .collect()
}

/// The app on `THREE` with the authors in read mode, then in write mode with the cursor at
/// `(row, col)`.
fn written_at(name: &str, row: usize, col: usize) -> (PathBuf, Driver) {
    let (root, mut a) = opened(name, THREE);
    ask(&mut a, &[]);
    answer(&mut a, &AUTHORS);
    key(&mut a, KeyCode::Char('i'));
    a.editor(docs::Msg::editor_cursor(row, col));
    (root, a)
}

// DOC-19 (D28-12): an edit in write mode moves each annotation with its line, also when the editor
// names more lines than changed: a new first line typed and split off with Enter.
#[tokio::test]
async fn a_new_first_line_in_write_mode_moves_the_annotations_with_their_lines() {
    let (root, mut a) = written_at("annotations-write-first", 0, 0);
    "// head"
        .chars()
        .for_each(|c| key(&mut a, KeyCode::Char(c)));
    key(&mut a, KeyCode::Enter);
    key(&mut a, KeyCode::Esc);
    let all = [
        ("Ann, 2 days ago", "fn one() {"),
        ("Bob, a week ago", "fn two() {"),
        ("Cy, today", "fn three() {"),
    ];
    assert_eq!(over(&a), authors_over(&all));
    let _ = fs::remove_dir_all(&root);
}

// DOC-19, DOC-20 (D28-12, D28-6): Enter at the start of an annotated line in write mode moves its
// annotation down with it; the next ask with the places of the methods reserves no place twice.
#[tokio::test]
async fn enter_at_the_start_of_an_annotated_line_moves_its_annotation() {
    let (root, mut a) = written_at("annotations-write-enter", METHODS[1], 0);
    key(&mut a, KeyCode::Enter);
    key(&mut a, KeyCode::Esc);
    let all = [
        ("Ann, 2 days ago", "fn one() {"),
        ("Bob, a week ago", "fn two() {"),
        ("Cy, today", "fn three() {"),
    ];
    assert_eq!(over(&a), authors_over(&all));
    ask(&mut a, &[(1, 1), (5, 1), (8, 1)]);
    assert_eq!(over(&a), authors_over(&all), "no place of a method twice");
    let _ = fs::remove_dir_all(&root);
}

// DOC-19 (D28-12, D28-6): a delete of a method in write mode by a selection of its lines takes its
// annotation away and moves the next one up with its line.
#[tokio::test]
async fn a_delete_of_annotated_lines_in_write_mode_takes_the_annotation_away() {
    let (root, mut a) = written_at("annotations-write-delete", METHODS[1], 0);
    a.editor(docs::Msg::editor_anchor((METHODS[1], 0)));
    a.editor(docs::Msg::editor_cursor(METHODS[2], 0));
    key(&mut a, KeyCode::Backspace);
    key(&mut a, KeyCode::Esc);
    assert_eq!(
        over(&a),
        authors_over(&[
            ("Ann, 2 days ago", "fn one() {"),
            ("Cy, today", "fn three() {")
        ])
    );
    let _ = fs::remove_dir_all(&root);
}

// DOC-19 (D28-15): ctrl-z and ctrl-y of one save with edits in two places, above the first and
// below the last annotated line, keep each annotation over its line.
#[tokio::test]
async fn undo_and_redo_of_edits_in_two_places_keep_the_annotations_on_their_lines() {
    let (root, mut a) = written_at("annotations-undo-two-places", 0, 0);
    "// head"
        .chars()
        .for_each(|c| key(&mut a, KeyCode::Char(c)));
    key(&mut a, KeyCode::Enter);
    a.editor(docs::Msg::editor_cursor(11, 0));
    "// tail"
        .chars()
        .for_each(|c| key(&mut a, KeyCode::Char(c)));
    key(&mut a, KeyCode::Enter);
    a.save();
    let all = [
        ("Ann, 2 days ago", "fn one() {"),
        ("Bob, a week ago", "fn two() {"),
        ("Cy, today", "fn three() {"),
    ];
    ctrl(&mut a, 'z');
    key(&mut a, KeyCode::Esc);
    assert_eq!(over(&a), authors_over(&all), "after the undo");
    key(&mut a, KeyCode::Char('i'));
    ctrl(&mut a, 'y');
    key(&mut a, KeyCode::Esc);
    assert_eq!(over(&a), authors_over(&all), "after the redo");
    let _ = fs::remove_dir_all(&root);
}

/// A second code file beside `FILE`.
const OTHER: &str = "src/other.rs";

// DOC-24, TICKET-1, TICKET-7 (D28-9): an answer to the ask of an earlier document of the same file
// does not apply to the text of a later one: the ask ends with its document, and a new ask never
// takes the ticket of an earlier one.
#[tokio::test]
async fn an_answer_to_an_earlier_document_of_the_file_is_dropped() {
    let (root, mut a) = opened("annotations-earlier", THREE);
    fs::write(root.join(OTHER), "fn other() {}\n").expect("the other file");
    ask(&mut a, &[]);
    let old = query::docs(&a)
        .annotations_asked()
        .expect("the ask of the first document");
    a.open_file(root.join(OTHER));
    a.tick();
    fs::write(root.join(FILE), format!("// a new first line\n{THREE}")).expect("the new text");
    a.open_file(root.join(FILE));
    a.tick();
    let rows = |a: &Driver| shown(a).text.len();
    let plain = rows(&a);
    let late = |a: &mut Driver| {
        let path = root.join(FILE);
        a.send(annotated(Box::new(Annotated {
            path,
            ticket: old.0,
            version: old.1,
            annotations: annotations(&AUTHORS),
        })));
    };
    assert_eq!(
        query::docs(&a).document_kept().map(|k| k.edits()),
        Some(old.1),
        "the new text has the version of the old ask"
    );
    late(&mut a);
    assert_eq!(
        rows(&a),
        plain,
        "the ask of the earlier document ended with it"
    );
    ask(&mut a, &[]);
    assert_ne!(
        query::docs(&a).annotations_asked().map(|(t, _)| t),
        Some(old.0),
        "a new ticket"
    );
    late(&mut a);
    assert_eq!(rows(&a), plain, "the answer of the old ticket is dropped");
    answer(&mut a, &AUTHORS);
    assert_eq!(rows(&a), plain + 3);
    let _ = fs::remove_dir_all(&root);
}

// NOTE-28, DOC-22 (D28-3): the cursor at the end of a line keeps its line across write mode and
// read mode, also when the next line has an annotation: it does not go to the next line.
#[tokio::test]
async fn the_cursor_at_a_line_end_keeps_its_line_across_modes() {
    let (root, mut a) = opened("annotations-line-end", THREE);
    ask(&mut a, &[]);
    answer(&mut a, &AUTHORS);
    for (line, col) in [(0, 8), (3, 5), (6, 5), (3, 4)] {
        key(&mut a, KeyCode::Char('i'));
        a.editor(docs::Msg::editor_cursor(line, col));
        key(&mut a, KeyCode::Esc);
        let row = shown(&a).rows[line];
        assert_eq!(
            query::docs(&a).read_cursor().0,
            row,
            "the read cursor on line {line} after col {col}"
        );
    }
    let _ = fs::remove_dir_all(&root);
}

/// The text that `y` copies in read mode.
fn copied(a: &mut Driver) -> String {
    let y = Msg::Key(KeyEvent::new(KeyCode::Char('y'), KeyModifiers::NONE));
    let cmds = a.commands_of(y, clock::now());
    cmds.into_iter()
        .find_map(|c| {
            if let Cmd::Copies(copies::Cmd::Copy(text)) = c {
                Some(text)
            } else {
                None
            }
        })
        .expect("a copy")
}

// DOC-19, DOC-22 (D28-5, A6): an annotation is no text: a selection over an author row, and the
// paragraph under the cursor, copy no text of an annotation, and the find takes none.
#[tokio::test]
async fn a_selection_takes_no_annotation_text() {
    let (root, mut a) = opened("annotations-selection", THREE);
    ask(&mut a, &[]);
    answer(&mut a, &AUTHORS);
    let g = shown(&a);
    let end_of =
        |row: usize| docs::Msg::read_place(row, g.text[row].trim_end().chars().count() - 1);
    cursor_to(&mut a, g.rows[METHODS[1] - 1]);
    key(&mut a, KeyCode::Char('v'));
    a.reader(end_of(g.rows[METHODS[1]]));
    assert_eq!(
        copied(&mut a),
        "}\n    fn two() {",
        "the selection over the author row"
    );
    cursor_to(&mut a, g.rows[METHODS[1]]);
    assert_eq!(
        copied(&mut a),
        "fn two() {\n        2\n    }",
        "the paragraph under the cursor ends at an annotation"
    );
    cursor_to(&mut a, g.rows[METHODS[1] - 1]);
    key(&mut a, KeyCode::Char('v'));
    a.reader(end_of(g.rows[METHODS[1]]));
    key(&mut a, KeyCode::Char('/'));
    let seed = query::docs(&a).find_view().query.text().to_string();
    assert_eq!(seed, "}⏎    fn two() {", "the find takes no annotation");
    let _ = fs::remove_dir_all(&root);
}

// DOC-22 (D28-10): a move left from the first char of a row under an annotation goes up over it,
// to the end of the row above.
#[tokio::test]
async fn a_move_left_goes_up_over_an_annotation() {
    let (root, mut a) = opened("annotations-left", THREE);
    ask(&mut a, &[]);
    answer(&mut a, &AUTHORS);
    let g = shown(&a);
    cursor_to(&mut a, g.rows[METHODS[1]]);
    assert_eq!(
        query::docs(&a).read_cursor().1,
        0,
        "the first char of the row"
    );
    key(&mut a, KeyCode::Char('h'));
    assert_eq!(
        query::docs(&a).read_cursor().0,
        g.rows[METHODS[1] - 1],
        "up over the author row"
    );
    let _ = fs::remove_dir_all(&root);
}

// DOC-21, DOC-4 (D28-10): new annotation rows above the cursor keep its place in the text, also
// the column that a move up or down wants.
#[tokio::test]
async fn new_annotation_rows_keep_the_column_of_the_cursor() {
    let (root, mut a) = opened("annotations-column", THREE);
    let g = shown(&a);
    cursor_to(&mut a, g.rows[7]);
    a.reader(docs::Msg::read_place(g.rows[7], 15));
    key(&mut a, KeyCode::Char('j'));
    ask(&mut a, &[]);
    answer(&mut a, &AUTHORS[..1]);
    key(&mut a, KeyCode::Char('k'));
    assert_eq!(
        query::docs(&a).read_cursor(),
        (shown(&a).rows[7], 15),
        "the column that the move wants"
    );
    let _ = fs::remove_dir_all(&root);
}

// DOC-22 (D28-10): new rows that put the cursor on an annotation row move it off at the fit, also
// when its place in the text stays the same: the cursor was on the row above the author row.
#[tokio::test]
async fn the_fit_moves_the_cursor_off_an_annotation() {
    let (root, mut a) = opened("annotations-fit", THREE);
    ask(&mut a, &[]);
    answer(&mut a, &AUTHORS);
    let g = shown(&a);
    let author = g.rows[METHODS[1]] - 1;
    cursor_to(&mut a, g.rows[METHODS[1] - 1]);
    a.reader(docs::Msg::read_rows_moved(0, author, None));
    a.tick();
    assert!(
        !shown(&a).note[query::docs(&a).read_cursor().0],
        "the cursor is on a row of text"
    );
    let _ = fs::remove_dir_all(&root);
}

// DOC-19, NOTE-6: `copy` right after a drag of the mouse that ends on the row of an annotation
// copies no char of the row below the annotation: the end of the drag stays above it, and the copy
// is the text that the release copied, with no common left margin of its lines after the first.
#[tokio::test]
async fn copy_after_a_drag_that_ends_on_an_annotation_ends_above_it() {
    let (root, mut a) = opened("annotations-drag-end", THREE);
    ask(&mut a, &[]);
    answer(&mut a, &AUTHORS);
    let screen = draw(&mut a, 100, 40);
    let at = |part: &str| {
        let y = screen.iter().position(|r| r.contains(part)).expect(part);
        let x = screen[y][..screen[y].find(part).unwrap()].chars().count();
        (x as u16, y as u16)
    };
    let (from, to) = (at("one()"), at("week"));
    let mut mouse = |kind, (column, row): (u16, u16)| {
        a.on_mouse(MouseEvent {
            kind,
            column,
            row,
            modifiers: KeyModifiers::NONE,
        });
    };
    mouse(MouseEventKind::Down(MouseButton::Left), from);
    mouse(MouseEventKind::Drag(MouseButton::Left), to);
    mouse(MouseEventKind::Up(MouseButton::Left), to);
    draw(&mut a, 100, 40);
    let released = a.take_clip().expect("the release copies");
    assert!(!released.contains("two"), "{released:?}");
    let copy = copied(&mut a);
    assert!(
        !copy.contains("fn t"),
        "the end stays above the annotation: {copy:?}"
    );
    assert_eq!(copy, released);
    let _ = fs::remove_dir_all(&root);
}

// DOC-19, NOTE-6: a drag from right of the text of a row onto the annotation right below it holds
// no text: the release copies nothing, and `copy` right after it copies as with no selection, as
// after a click at the place of the press, not the start of the row below the annotation.
#[tokio::test]
async fn copy_after_a_drag_that_holds_only_an_annotation_copies_as_with_no_selection() {
    let (root, mut a) = opened("annotations-drag-empty", THREE);
    ask(&mut a, &[]);
    answer(&mut a, &AUTHORS);
    let screen = draw(&mut a, 100, 40);
    let y = screen
        .iter()
        .position(|r| r.contains("Bob"))
        .expect("the author row");
    let past = (screen[y - 1].trim_end().chars().count() + 2) as u16;
    let at = screen[y][..screen[y].find("week").unwrap()].chars().count() as u16;
    let (press, release) = ((past, y as u16 - 1), (at, y as u16));
    let mouse = |a: &mut Driver, kind, (column, row): (u16, u16)| {
        a.on_mouse(MouseEvent {
            kind,
            column,
            row,
            modifiers: KeyModifiers::NONE,
        });
    };
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), press);
    mouse(&mut a, MouseEventKind::Up(MouseButton::Left), press);
    let clicked = copied(&mut a);
    assert!(!clicked.contains("two"), "{clicked:?}");
    let _ = a.take_clip();
    mouse(&mut a, MouseEventKind::Down(MouseButton::Left), press);
    mouse(&mut a, MouseEventKind::Drag(MouseButton::Left), release);
    mouse(&mut a, MouseEventKind::Up(MouseButton::Left), release);
    draw(&mut a, 100, 40);
    assert_eq!(a.take_clip(), None, "the release copies nothing");
    assert_eq!(copied(&mut a), clicked);
    let _ = fs::remove_dir_all(&root);
}
