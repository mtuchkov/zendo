//! One text of the open document for read mode and write mode (DOC-1, DOC-2; plan 6.1 (b)): the
//! note pane holds the document in read mode too, and the read view shows that text.

use crate::common;
use common::{app, ctrl, draw, key, open_step, read_view_is, repo, saved, typ, until};
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::crossterm::event;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};
use std::{array, fs, iter};
use zendo::core::app::{Focus, Mode, Msg, files, fit, info, wake};
use zendo::core::editor::{Msg as EditorMsg, read};
use zendo::core::ui::theme;
use zendo::core::{app as core_app, docs, editor, library, ui};
use zendo::runtime::{Driver, clock, perform};
use zendo::setup::state::Recap;
use zendo::text::markdown;

const A: &str = "docs/notes/2026-11-20-a.md";
const B: &str = "docs/notes/2026-11-20-b.md";

fn rows(a: &Driver) -> Vec<String> {
    fit::shown(a, editor::Pass::Front).text.to_vec()
}

/// The blocks that the models rendered so far, also the live blocks of write mode: the view
/// renders none (MODEL-7).
fn blocks_made(a: &Driver) -> usize {
    a.docs.writer().renders() + a.docs.writer().live_renders()
}

// DOC-1, DOC-2: read mode shows the text that the note pane holds, not a copy of the library:
// a held text that differs from the file shows.
#[tokio::test]
async fn read_mode_shows_the_held_text() {
    let root = repo("doc-text-held", &[(A, "# A\n\nthe file\n")]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 30,
    });
    a.open_file(root.join(A));
    a.editor(EditorMsg::Hold {
        path: root.join(A),
        text: "# A\n\nthe held text".into(),
    });
    a.send(Msg::Tick);
    assert!(
        rows(&a).iter().any(|row| row == "the held text"),
        "{:#?}",
        rows(&a)
    );
    let _ = fs::remove_dir_all(&root);
}

// DOC-1, BUDGET-1: the note pane holds the open document in read mode, with a version; write mode
// goes on from that version, with no selection of before: the text is the same, and so is its
// version (A6R-11).
#[tokio::test]
async fn write_mode_goes_on_from_the_held_version() {
    let root = repo(
        "doc-text-version",
        &[(A, "# A\n\nfirst\n"), (B, "# B\n\nsecond\n")],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 30,
    });
    a.open_file(root.join(A));
    a.send(Msg::Tick);
    assert_eq!(
        a.docs.writer().editor().text(),
        "# A\n\nfirst",
        "read mode holds the open document"
    );
    a.open_file(root.join(B));
    a.send(Msg::Tick);
    assert_eq!(
        a.docs.writer().editor().text(),
        "# B\n\nsecond",
        "another document: the pane holds it"
    );
    let held = a.docs.writer().editor().version();
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    assert_eq!(
        a.docs.writer().editor().version(),
        held,
        "write mode keeps the version of read mode"
    );
    assert!(a.docs.writer().editor().anchor.is_none(), "no selection");
    let _ = fs::remove_dir_all(&root);
}

// DOC-1, UNDO-6: a change of the file in read mode is the new text of the held document, with a
// new version; the same text again changes nothing.
#[tokio::test]
async fn a_change_of_the_file_in_read_mode_is_the_new_held_text() {
    let root = repo("doc-text-change", &[(A, "# A\n\nold\n")]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 30,
    });
    a.open_file(root.join(A));
    a.send(Msg::Tick);
    let before = a.docs.writer().editor().version();
    a.editor(EditorMsg::External {
        path: root.join(A),
        text: "# A\n\nnew".into(),
    });
    assert_eq!(a.docs.writer().editor().text(), "# A\n\nnew");
    let changed = a.docs.writer().editor().version();
    assert!(changed > before, "a new version");
    a.editor(EditorMsg::External {
        path: root.join(A),
        text: "# A\n\nnew".into(),
    });
    assert_eq!(
        a.docs.writer().editor().version(),
        changed,
        "the same text: no new version"
    );
    assert!(rows(&a).iter().any(|row| row == "new"), "{:#?}", rows(&a));
    let _ = fs::remove_dir_all(&root);
}

// DOC-1, FAIL-1 (D1-1 of review part 1): `esc` after an empty last line in write mode, then a
// draw: the rows of read mode and the lines of the text agree, and nothing panics.
#[tokio::test]
async fn esc_after_an_empty_last_line_draws() {
    let root = repo("doc-text-empty-last", &[(A, "# A\n\ntext\n")]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 30,
    });
    a.open_file(root.join(A));
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    (0..3).for_each(|_| key(&mut a, KeyCode::Down));
    key(&mut a, KeyCode::End);
    key(&mut a, KeyCode::Enter);
    key(&mut a, KeyCode::Esc);
    draw(&mut a, 80, 30);
    let shown = fit::shown(&a, editor::Pass::Front);
    assert_eq!(
        shown.rows.len(),
        a.docs.writer().editor().lines.len(),
        "a row for each line of the held text"
    );
    let _ = fs::remove_dir_all(&root);
}

// UNDO-6, UNDO-12, DOC-1: the save trims the end of the text; write mode again goes on from the
// saved text, so `ctrl-z` takes back the edit of the user, with no question about a change of
// another writer.
#[tokio::test]
async fn a_trimmed_save_is_no_change_of_another_writer() {
    let root = repo("doc-text-trim", &[(A, "# A\n\ntext\n")]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 30,
    });
    a.open_file(root.join(A));
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    (0..3).for_each(|_| key(&mut a, KeyCode::Down));
    key(&mut a, KeyCode::End);
    typ(&mut a, "x ");
    key(&mut a, KeyCode::Esc);
    key(&mut a, KeyCode::Char('i'));
    assert!(
        !a.docs.writer().editor().external_next(),
        "the next undo is the edit of the user"
    );
    ctrl(&mut a, 'z');
    assert!(
        !a.docs.writer().asks_external(),
        "no question about another writer"
    );
    let _ = fs::remove_dir_all(&root);
}

// DOC-2: the key of the rows names the model that holds the text: a second start in the same
// thread, with another text of the file at the same version, shows its own text.
#[tokio::test]
async fn a_second_start_shows_its_own_text() {
    let root = repo("doc-text-second-start", &[(A, "# A\n\nfirst run\n")]);
    let mut first = app(&root);
    first.send(Msg::Resize {
        width: 80,
        height: 30,
    });
    first.open_file(root.join(A));
    first.send(Msg::Tick);
    assert!(
        draw(&mut first, 80, 30)
            .iter()
            .any(|row| row.contains("first run"))
    );
    fs::write(root.join(A), "# A\n\nsecond run\n").unwrap();
    let mut second = app(&root);
    second.send(Msg::Resize {
        width: 80,
        height: 30,
    });
    second.open_file(root.join(A));
    second.send(Msg::Tick);
    assert_eq!(
        second.docs.writer().editor().version(),
        first.docs.writer().editor().version(),
        "the same version"
    );
    let screen = draw(&mut second, 80, 30);
    assert!(
        screen.iter().any(|row| row.contains("second run")),
        "{}",
        screen.join("\n")
    );
    let _ = fs::remove_dir_all(&root);
}

// VIEW-6, DOC-2: the rows of write mode name the model that holds the text: two apps in one
// thread write different texts into the same note, at the same version, and each draws its own,
// with its own tags in the head.
#[tokio::test]
async fn two_apps_in_write_mode_draw_their_own_rows() {
    let root = repo("doc-text-two-apps-write", &[(A, "# Idea\n\nthe body\n")]);
    let write = |typed: &str| {
        let mut a = app(&root);
        a.send(Msg::Resize {
            width: 80,
            height: 30,
        });
        a.open_file(root.join(A));
        a.focus_on(Focus::Note);
        key(&mut a, KeyCode::Char('i'));
        typ(&mut a, typed);
        let screen = draw(&mut a, 80, 30).join("\n");
        (a, screen)
    };
    let (first, screen) = write("AAAA #alpha");
    assert!(
        screen.contains("AAAA") && screen.contains("#alpha"),
        "{screen}"
    );
    let (second, screen) = write("BBBB #bravo");
    assert_eq!(
        second.docs.writer().editor().version(),
        first.docs.writer().editor().version(),
        "the same version"
    );
    assert_ne!(
        second.docs.writer().editor().text(),
        first.docs.writer().editor().text()
    );
    assert!(
        screen.contains("BBBB") && !screen.contains("AAAA"),
        "{screen}"
    );
    assert!(
        screen.contains("#bravo") && !screen.contains("#alpha"),
        "the tags of its own text: {screen}"
    );
    let _ = fs::remove_dir_all(&root);
}

/// The head of the note pane of `a` as the key of read mode has it now, with no fit.
fn head_now(a: &Driver) -> String {
    let note = info::note(a).expect("the note").clone();
    let area = ui::layout(a, editor::Pass::Front)
        .note_area()
        .expect("the note pane");
    ui::read_key(
        a,
        editor::Pass::Front,
        &note,
        usize::from(ui::read_area(a, area).1.width),
    )
    .1
    .join("\n")
}

// DOC-2, BUDGET-1 (D21-4): the head takes the tags of the model only while the model is of the
// text that the note pane holds: a new text of the note pane, from outside, has the tags of the new
// text in its head and in its key before the model takes it.
#[tokio::test]
async fn the_head_has_the_tags_of_a_new_text_before_the_model_takes_it() {
    let root = repo("doc-text-tags-new-text", &[(A, "# Idea\n\nAAAA #alpha\n")]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 30,
    });
    a.open_file(root.join(A));
    a.focus_on(Focus::Note);
    let screen = draw(&mut a, 80, 30).join("\n");
    assert!(screen.contains("#alpha"), "{screen}");
    let path = root.join(A);
    // The head as the fit of the model asks for it, after the new text and before the model.
    a.alone(|app, _| {
        docs::Docs::update(
            &mut app.docs,
            docs::Msg::Editor(EditorMsg::Hold {
                path,
                text: "# Idea\n\nBBBB #bravo".into(),
            }),
            app.now,
        )
    });
    let head = head_now(&a);
    assert!(
        head.contains("#bravo") && !head.contains("#alpha"),
        "the head of the new text: {head}"
    );
    let _ = fs::remove_dir_all(&root);
}

// VIEW-6, DOC-2 (D21-3): while the model is of an earlier version of the text of write mode, the
// head scans the tags of the text under the app and the version: two apps in one thread with
// different texts of one note at the same version each have the tags of their own text.
#[tokio::test]
async fn two_apps_have_the_tags_of_their_own_text_before_the_model_takes_it() {
    let root = repo("doc-text-two-apps-tags", &[(A, "# Idea\n\nthe body\n")]);
    let write = |line: &str| {
        let mut a = app(&root);
        a.send(Msg::Resize {
            width: 80,
            height: 30,
        });
        a.open_file(root.join(A));
        a.focus_on(Focus::Note);
        key(&mut a, KeyCode::Char('i'));
        draw(&mut a, 80, 30);
        let text = line.to_string();
        // The head as the fit of the model asks for it, after the edit and before the model.
        a.alone(|app, _| {
            docs::Docs::update(
                &mut app.docs,
                docs::Msg::Editor(EditorMsg::Line { row: 2, text }),
                app.now,
            )
        });
        let head = head_now(&a);
        (a, head)
    };
    let (first, head) = write("AAAA #alpha");
    assert!(head.contains("#alpha"), "{head}");
    let (second, head) = write("BBBB #bravo");
    assert_eq!(
        second.docs.writer().editor().version(),
        first.docs.writer().editor().version(),
        "the same version"
    );
    assert!(
        head.contains("#bravo") && !head.contains("#alpha"),
        "the tags of its own text: {head}"
    );
    let _ = fs::remove_dir_all(&root);
}

// VIEW-6, FLOAT-1: two floats opened at the same time each show their own text: the rows of write
// mode name the float by the count of the floats opened, not by its time.
#[tokio::test]
async fn two_floats_opened_at_one_time_show_their_own_text() {
    let root = repo("doc-text-two-floats", &[(A, "# A\n\nthe note\n")]);
    let mut a = app(&root);
    // Each message of the test comes at one time: the floats open at the time of their step.
    a.freeze();
    a.send(Msg::Resize {
        width: 80,
        height: 30,
    });
    a.open_file(root.join(A));
    a.focus_on(Focus::Note);
    let float = |a: &mut Driver, typed: &str| {
        a.editor(EditorMsg::OpenFloat { error: None });
        let opened = a.docs.writer().float().map(|f| f.opened);
        typ(a, typed);
        let screen = draw(a, 80, 30).join("\n");
        a.editor(EditorMsg::CloseFloat);
        (screen, opened)
    };
    let (screen, first) = float(&mut a, "AAAA");
    assert!(screen.contains("AAAA"));
    let (screen, second) = float(&mut a, "BBBB");
    assert!(
        first.is_some() && first == second,
        "one time: {first:?}, {second:?}"
    );
    assert!(
        screen.contains("BBBB") && !screen.contains("AAAA"),
        "{screen}"
    );
    let _ = fs::remove_dir_all(&root);
}

// DOC-1, TEXT-2: a paste whose text comes after write mode ended changes no text of read mode.
#[tokio::test]
async fn a_late_paste_changes_no_text_of_read_mode() {
    use zendo::core::app::PasteInto;
    let root = repo("doc-text-late-paste", &[(A, "# A\n\ntext\n")]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 30,
    });
    a.open_file(root.join(A));
    a.send(Msg::Tick);
    let before = a.docs.writer().editor().text();
    a.send(Msg::Clipboard {
        into: PasteInto::Editor,
        image: None,
        text: Some("PASTED".into()),
        files: None,
    });
    assert_eq!(
        a.docs.writer().editor().text(),
        before,
        "read mode keeps its text"
    );
    assert!(!rows(&a).iter().any(|row| row.contains("PASTED")));
    let _ = fs::remove_dir_all(&root);
}

/// A click at `x`, `y` of the screen.
fn click(a: &mut Driver, x: u16, y: u16) {
    use ratatui::crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        a.on_mouse(MouseEvent {
            kind,
            column: x,
            row: y,
            modifiers: KeyModifiers::NONE,
        });
    }
}

// DOC-1, TEXT-14: a click on a task in read mode changes the task in the text that read mode
// shows.
#[tokio::test]
async fn the_task_click_takes_the_held_text() {
    let root = repo("doc-text-task", &[(A, "# A\n\n- [ ] milk\n")]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 120,
        height: 30,
    });
    a.open_file(root.join(A));
    a.editor(EditorMsg::Hold {
        path: root.join(A),
        text: "# A\n\nheld line\n\n- [ ] milk".into(),
    });
    let screen = draw(&mut a, 120, 30);
    let y = screen
        .iter()
        .position(|row| row.contains('☐'))
        .expect("the box of the task");
    let x = screen[y].chars().position(|c| c == '☐').unwrap();
    click(&mut a, x as u16, y as u16);
    assert_eq!(
        fs::read_to_string(root.join(A)).unwrap(),
        "# A\n\nheld line\n\n- [x] milk\n",
        "the task of the held text"
    );
    let _ = fs::remove_dir_all(&root);
}

// DOC-1: write mode starts on the text that read mode shows.
#[tokio::test]
async fn write_mode_starts_on_the_held_text() {
    let root = repo("doc-text-write-held", &[(A, "# A\n\nthe file\n")]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 30,
    });
    a.open_file(root.join(A));
    a.focus_on(Focus::Note);
    a.editor(EditorMsg::Hold {
        path: root.join(A),
        text: "# A\n\nthe held text".into(),
    });
    key(&mut a, KeyCode::Char('i'));
    assert_eq!(a.docs.writer().editor().text(), "# A\n\nthe held text");
    let _ = fs::remove_dir_all(&root);
}

// UNDO-6, DOC-1: a document that opens while write mode runs saves it; the note pane then holds
// the saved text, so write mode again has no change of another writer to undo.
#[tokio::test]
async fn an_open_in_write_mode_holds_the_saved_text() {
    let root = repo("doc-text-open-trim", &[(A, "# A\n\ntext\n")]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 30,
    });
    a.open_file(root.join(A));
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    (0..3).for_each(|_| key(&mut a, KeyCode::Down));
    key(&mut a, KeyCode::End);
    typ(&mut a, "x ");
    a.open_file(root.join(A));
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    assert!(
        !a.docs.writer().editor().external_next(),
        "the next undo is the edit of the user"
    );
    let _ = fs::remove_dir_all(&root);
}

// DOC-4: `the_cursor_stays_on_its_symbol_after_a_resize`: the cursor on a symbol in the third row
// of a wrapped paragraph; after the message of a narrower screen, the cursor is on the same
// symbol, in the row that the new wrap gives.
#[tokio::test]
async fn the_cursor_stays_on_its_symbol_after_a_resize() {
    let words: String = (0..60).map(|n| format!("w{n} ")).collect();
    let root = repo(
        "doc-text-resize",
        &[(A, &format!("# A\n\n{}\n", words.trim_end()))],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 100,
        height: 40,
    });
    a.open_file(root.join(A));
    a.focus_on(Focus::Note);
    let shown = rows(&a);
    let first = shown
        .iter()
        .position(|row| row.starts_with("w0 "))
        .expect("the paragraph");
    let row = first + 2;
    let col = shown[row].find("w").expect("a word in the third row") + 1;
    a.reader(read::Msg::Place { row, col });
    let symbol = |a: &Driver| {
        let (row, col) = (a.docs.writer().view().row(), a.docs.writer().view().col());
        let text = &rows(a)[row];
        let start = text[..text.char_indices().nth(col).map_or(text.len(), |(i, _)| i)]
            .rfind(' ')
            .map_or(0, |i| i + 1);
        text[start..]
            .split(' ')
            .next()
            .unwrap_or_default()
            .to_string()
    };
    let before = symbol(&a);
    a.send(Msg::Resize {
        width: 60,
        height: 40,
    });
    assert_ne!(
        rows(&a)[a.docs.writer().view().row()],
        shown[row],
        "the wrap changed"
    );
    assert_eq!(symbol(&a), before, "the cursor is on the same word");
    let _ = fs::remove_dir_all(&root);
}

// DOC-4, NOTE-31: `esc` after an edit puts the read cursor where the write cursor was: the new
// rows of the edited text do not take it back to its place before write mode.
#[tokio::test]
async fn esc_after_an_edit_keeps_the_place_of_write_mode() {
    let root = repo(
        "doc-text-esc-edit",
        &[(
            A,
            "# A\n\nfirst paragraph\n\nsecond paragraph\n\nthird paragraph\n",
        )],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 30,
    });
    a.open_file(root.join(A));
    a.focus_on(Focus::Note);
    let first = rows(&a)
        .iter()
        .position(|row| row.starts_with("first"))
        .unwrap();
    a.reader(read::Msg::Place { row: first, col: 2 });
    key(&mut a, KeyCode::Char('i'));
    (0..4).for_each(|_| key(&mut a, KeyCode::Down));
    key(&mut a, KeyCode::Home);
    typ(&mut a, "X");
    key(&mut a, KeyCode::Esc);
    let row = a.docs.writer().view().row();
    assert!(
        rows(&a)[row].starts_with("Xthird"),
        "the read cursor is on the edit: {:?}",
        rows(&a)[row]
    );
    let _ = fs::remove_dir_all(&root);
}

// DOC-4: the selection keeps its text after a resize, and a cursor on the title of the head keeps
// its row.
#[tokio::test]
async fn the_selection_and_the_head_keep_their_places_after_a_resize() {
    let words: String = (0..60).map(|n| format!("w{n} ")).collect();
    let root = repo(
        "doc-text-resize-sel",
        &[(A, &format!("# A\n\n{}\n", words.trim_end()))],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 100,
        height: 40,
    });
    a.open_file(root.join(A));
    a.focus_on(Focus::Note);
    let first = rows(&a)
        .iter()
        .position(|row| row.starts_with("w0 "))
        .unwrap();
    a.reader(read::Msg::Place { row: first, col: 4 });
    a.reader(read::Msg::Select);
    a.reader(read::Msg::Place {
        row: first + 2,
        col: 6,
    });
    let words = |a: &Driver| {
        a.docs
            .writer()
            .view()
            .selection_text(&rows(a), &[])
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    };
    let selected = words(&a);
    a.send(Msg::Resize {
        width: 60,
        height: 40,
    });
    assert_eq!(words(&a), selected, "the same text is selected");
    a.reader(read::Msg::Unselect);
    a.reader(read::Msg::Place { row: 0, col: 0 });
    a.send(Msg::Resize {
        width: 100,
        height: 40,
    });
    assert_eq!(
        a.docs.writer().view().row(),
        0,
        "the cursor on the title stays on it"
    );
    a.reader(read::Msg::Select);
    a.reader(read::Msg::Place {
        row: first + 1,
        col: 2,
    });
    a.send(Msg::Resize {
        width: 60,
        height: 40,
    });
    assert_eq!(
        a.docs.writer().view().anchor().map(|(row, _)| row),
        Some(0),
        "the other end on the title stays on it"
    );
    let _ = fs::remove_dir_all(&root);
}

// DOC-4: a placement that puts the read cursor on the rows position of its old place is a move
// too: `esc` after an edit that adds a line puts the cursor on the line of the write cursor.
#[tokio::test]
async fn a_placement_on_the_old_position_is_a_move() {
    let root = repo(
        "doc-text-same-pos",
        &[(A, "# A\n\naaa\n\nbbb\n\nshort\n\ntarget line\n")],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 30,
    });
    a.open_file(root.join(A));
    a.focus_on(Focus::Note);
    // A line added in a paragraph: the lines after it move, their rows do not.
    let short = rows(&a)
        .iter()
        .position(|row| row.starts_with("short"))
        .unwrap();
    a.reader(read::Msg::Place { row: short, col: 2 });
    key(&mut a, KeyCode::Char('i'));
    a.editor(EditorMsg::Cursor { row: 2, col: 3 });
    key(&mut a, KeyCode::Enter);
    typ(&mut a, "ccc");
    let line = a
        .docs
        .writer()
        .editor()
        .lines
        .iter()
        .position(|line| line == "short")
        .unwrap();
    a.editor(EditorMsg::Cursor { row: line, col: 2 });
    key(&mut a, KeyCode::Esc);
    let row = a.docs.writer().view().row();
    assert!(
        rows(&a)[row].starts_with("short"),
        "the read cursor is on the line of the write cursor: {:?}",
        rows(&a)[row]
    );
    let _ = fs::remove_dir_all(&root);
}

// DOC-4: `+` with no selection opens the chat, and the note gets narrower in the same update: the
// read cursor stays on its word; a change of the selection is no move of the cursor.
#[tokio::test]
async fn the_cursor_keeps_its_word_when_the_chat_opens() {
    let words: String = (0..80).map(|n| format!("w{n} ")).collect();
    let root = repo(
        "doc-text-chat-opens",
        &[(A, &format!("# A\n\n{}\n", words.trim_end()))],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 90,
        height: 40,
    });
    a.open_file(root.join(A));
    a.focus_on(Focus::Note);
    let row = rows(&a)
        .iter()
        .position(|row| row.contains("w42 "))
        .unwrap();
    let col = rows(&a)[row]
        .chars()
        .collect::<String>()
        .find("w42 ")
        .unwrap();
    a.reader(read::Msg::Place { row, col });
    let word = |a: &Driver| {
        rows(a)[a.docs.writer().view().row()]
            .chars()
            .skip(a.docs.writer().view().col())
            .take_while(|c| *c != ' ')
            .collect::<String>()
    };
    assert_eq!(word(&a), "w42");
    key(&mut a, KeyCode::Char('+'));
    assert!(a.docs.writer().view().anchor().is_none(), "no selection");
    assert_eq!(word(&a), "w42", "the cursor stays on its word");
    let _ = fs::remove_dir_all(&root);
}

// DOC-4: `+` with a selection adds it to the chat and ends it while the note gets narrower: the
// new rows bring no selection back, and the cursor stays on its word.
#[tokio::test]
async fn an_ended_selection_stays_ended_when_the_chat_opens() {
    let words: String = (0..80).map(|n| format!("w{n} ")).collect();
    let root = repo(
        "doc-text-chat-sel",
        &[(A, &format!("# A\n\n{}\n", words.trim_end()))],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 90,
        height: 40,
    });
    a.open_file(root.join(A));
    a.focus_on(Focus::Note);
    let at = |a: &Driver, word: &str| {
        let row = rows(a)
            .iter()
            .position(|row| row.contains(&format!("{word} ")))
            .unwrap();
        (row, rows(a)[row].find(&format!("{word} ")).unwrap())
    };
    let (row, col) = at(&a, "w30");
    a.reader(read::Msg::Place { row, col });
    a.reader(read::Msg::Select);
    let (row, col) = at(&a, "w42");
    a.reader(read::Msg::Place { row, col });
    key(&mut a, KeyCode::Char('+'));
    assert_eq!(a.docs.writer().view().anchor(), None, "the selection ended");
    let word = rows(&a)[a.docs.writer().view().row()]
        .chars()
        .skip(a.docs.writer().view().col())
        .take_while(|c| *c != ' ')
        .collect::<String>();
    assert_eq!(word, "w42", "the cursor stays on its word");
    let _ = fs::remove_dir_all(&root);
}

// DOC-4, FILES-54: the place where the user left a document is a place in its text: the next
// start in a terminal of another width puts the read cursor on the same word.
#[tokio::test]
async fn the_left_place_is_a_place_in_the_text() {
    let words: String = (0..80).map(|n| format!("w{n} ")).collect();
    let root = repo(
        "doc-text-left-place",
        &[(A, &format!("# A\n\n{}\n", words.trim_end()))],
    );
    let word = |a: &Driver| {
        rows(a)[a.docs.writer().view().row()]
            .chars()
            .skip(a.docs.writer().view().col())
            .take_while(|c| *c != ' ')
            .collect::<String>()
    };
    {
        let mut a = app(&root);
        a.send(Msg::Resize {
            width: 100,
            height: 40,
        });
        a.open_file(root.join(A));
        a.focus_on(Focus::Note);
        let row = rows(&a)
            .iter()
            .position(|row| row.contains("w42 "))
            .unwrap();
        let col = rows(&a)[row].find("w42 ").unwrap();
        a.reader(read::Msg::Place { row, col });
        a.tick();
        a.tick();
        assert_eq!(word(&a), "w42");
        a.quit();
        assert!(a.settle_quit());
    }
    let mut a = app(&root);
    a.tick();
    a.send(Msg::Resize {
        width: 60,
        height: 40,
    });
    assert_eq!(word(&a), "w42", "the same word in another width");
    let _ = fs::remove_dir_all(&root);
}

// DOC-4, FILES-54: across a start in another width, the read cursor keeps its row on the screen
// and its word; a cursor on the title keeps the title; a document that opened in the same step as
// the quit takes no place of the document before it.
#[tokio::test]
async fn the_left_place_keeps_the_screen_row_the_head_and_its_document() {
    let words: String = (0..600).map(|n| format!("w{n} ")).collect();
    let root = repo(
        "doc-text-left-row",
        &[
            (A, &format!("# A\n\n{}\n", words.trim_end())),
            (B, "# B\n\nbee\n"),
        ],
    );
    let word = |a: &Driver| {
        rows(a)[a.docs.writer().view().row()]
            .chars()
            .skip(a.docs.writer().view().col())
            .take_while(|c| *c != ' ')
            .collect::<String>()
    };
    let left = quit_on_w300_near_the_top(&root);
    let mut a = start_at(&root, 34);
    assert_eq!(
        (word(&a), screen_row(&a)),
        ("w300".to_string(), left),
        "the word on the same row of the screen"
    );
    a.reader(read::Msg::Place { row: 0, col: 0 });
    (0..2).for_each(|_| a.tick());
    a.quit();
    assert!(a.settle_quit());
    let mut a = start_at(&root, 100);
    assert_eq!(
        a.docs.writer().view().row(),
        0,
        "the cursor on the title stays on it"
    );
    let row = rows(&a)
        .iter()
        .position(|row| row.contains("w300 "))
        .unwrap();
    a.reader(read::Msg::Place { row, col: 0 });
    (0..2).for_each(|_| a.tick());
    a.open_file(root.join(B));
    a.quit();
    assert!(a.settle_quit());
    let a = start_at(&root, 100);
    assert_eq!(a.docs.library_view().current, Some(root.join(B)).as_ref());
    assert_eq!(a.docs.writer().view().row(), 0, "B takes no place of A");
    let _ = fs::remove_dir_all(&root);
}

/// The row of the read cursor on the screen.
fn screen_row(a: &Driver) -> usize {
    a.docs.writer().view().row() - a.docs.writer().view().scroll()
}

/// The app of `root` that starts in a terminal `width` cells wide.
fn start_at(root: &Path, width: u16) -> Driver {
    let mut a = app(root);
    a.tick();
    a.send(Msg::Resize { width, height: 30 });
    a
}

/// A start 120 cells wide that quits with the read cursor on the word `w300` near the top of the
/// screen: the row of the cursor on the screen.
fn quit_on_w300_near_the_top(root: &Path) -> usize {
    let mut a = start_at(root, 120);
    a.open_file(root.join(A));
    a.focus_on(Focus::Note);
    let row = rows(&a)
        .iter()
        .position(|row| row.contains("w300 "))
        .unwrap();
    let col = rows(&a)[row].find("w300 ").unwrap();
    a.reader(read::Msg::Jump(row));
    a.reader(read::Msg::Place { row, col });
    (0..2).for_each(|_| a.tick());
    assert!(
        screen_row(&a) < 10,
        "the cursor near the top of the screen: {}",
        screen_row(&a)
    );
    a.quit();
    assert!(a.settle_quit());
    screen_row(&a)
}

// DOC-4: a new text of the document keeps the read cursor on its line where the line is still
// there: lines added above it move it down with its line.
#[tokio::test]
async fn a_new_text_keeps_the_cursor_on_its_line() {
    let root = repo(
        "doc-text-new-lines",
        &[(A, "# A\n\nalpha\n\nbeta\n\ngamma\n")],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 30,
    });
    a.open_file(root.join(A));
    a.focus_on(Focus::Note);
    let row = rows(&a).iter().position(|row| row == "gamma").unwrap();
    a.reader(read::Msg::Place { row, col: 2 });
    a.send(Msg::Tick);
    a.editor(EditorMsg::External {
        path: root.join(A),
        text: "# A\n\nnew\n\nlines\n\nalpha\n\nbeta\n\ngamma".into(),
    });
    a.send(Msg::Tick);
    assert_eq!(
        rows(&a)[a.docs.writer().view().row()],
        "gamma",
        "the cursor moved with its line"
    );
    assert_eq!(a.docs.writer().view().col(), 2);
    let _ = fs::remove_dir_all(&root);
}

// DOC-4: a read cursor on the bullet of an item keeps it after a new wrap.
#[tokio::test]
async fn a_cursor_on_a_bullet_keeps_it_after_a_resize() {
    let root = repo(
        "doc-text-bullet",
        &[(
            A,
            "# A\n\n- the first item of the list\n- the second item\n",
        )],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 30,
    });
    a.open_file(root.join(A));
    a.focus_on(Focus::Note);
    let row = rows(&a)
        .iter()
        .position(|row| row.contains("second"))
        .unwrap();
    a.reader(read::Msg::Place { row, col: 0 });
    a.send(Msg::Tick);
    a.send(Msg::Resize {
        width: 60,
        height: 30,
    });
    let row = a.docs.writer().view().row();
    assert!(rows(&a)[row].contains("second"), "{:?}", rows(&a)[row]);
    assert_eq!(a.docs.writer().view().col(), 0, "on the bullet");
    let _ = fs::remove_dir_all(&root);
}

// DOC-4: a cursor on the indent of a wrapped item keeps its word over new wraps: the decoration
// before it goes only where the new row has decoration before the place.
#[tokio::test]
async fn a_cursor_on_the_indent_of_a_wrapped_item_keeps_its_word() {
    let item: String = (0..40).map(|n| format!("i{n} ")).collect();
    let root = repo(
        "doc-text-indent",
        &[(A, &format!("# A\n\n- {}\n", item.trim_end()))],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 70,
        height: 30,
    });
    a.open_file(root.join(A));
    a.focus_on(Focus::Note);
    let first = rows(&a).iter().position(|row| row.contains("i0 ")).unwrap();
    a.reader(read::Msg::Place {
        row: first + 1,
        col: 0,
    });
    a.send(Msg::Tick);
    let next = |a: &Driver| {
        rows(a)[a.docs.writer().view().row()]
            .chars()
            .skip(a.docs.writer().view().col())
            .skip_while(|c| !c.is_alphanumeric())
            .take_while(|c| *c != ' ')
            .collect::<String>()
    };
    let word = next(&a);
    for width in [110, 90, 130, 70] {
        a.send(Msg::Resize { width, height: 30 });
        assert_eq!(next(&a), word, "at {width} columns");
    }
    let _ = fs::remove_dir_all(&root);
}

// DOC-4: a selection from the bullet of an item keeps its other end on that bullet over a new
// text with lines above and a new wrap: the selected text starts with the bullet.
#[tokio::test]
async fn the_other_end_on_a_bullet_goes_with_its_item() {
    let root = repo(
        "doc-text-anchor-bullet",
        &[(
            A,
            "# A\n\n- the first item\n- the second item\n\nafter the list\n",
        )],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 30,
    });
    a.open_file(root.join(A));
    a.focus_on(Focus::Note);
    let item = rows(&a)
        .iter()
        .position(|row| row.contains("second"))
        .unwrap();
    a.reader(read::Msg::Place { row: item, col: 0 });
    a.reader(read::Msg::Select);
    let after = rows(&a)
        .iter()
        .position(|row| row.starts_with("after"))
        .unwrap();
    a.reader(read::Msg::Place { row: after, col: 4 });
    a.send(Msg::Tick);
    a.editor(EditorMsg::External {
        path: root.join(A),
        text: "# A\n\nnew\n\nlines\n\n- the first item\n- the second item\n\nafter the list".into(),
    });
    a.send(Msg::Resize {
        width: 60,
        height: 30,
    });
    let anchor = a
        .docs
        .writer()
        .view()
        .anchor()
        .expect("the selection stays");
    assert!(
        rows(&a)[anchor.0].contains("second"),
        "the other end on its item: {:?}",
        rows(&a)[anchor.0]
    );
    assert_eq!(anchor.1, 0, "on the bullet");
    let _ = fs::remove_dir_all(&root);
}

// NOTE-28, NOTE-31: the read cursor on a bar of a wrapped code line goes to that bar in write mode:
// the marks of code go from the render through the model to the map of the cursor.
#[tokio::test]
async fn the_cursor_on_a_bar_of_code_keeps_it_in_write_mode() {
    // Bars at many places of a long line: some row of its wrap starts with spaces and a bar.
    let line: String = (0..40)
        .map(|k| format!("{}   │ y", "x".repeat(k)))
        .collect();
    let root = repo(
        "doc-text-code-bar",
        &[(A, &format!("# A\n\n```\n{line}\n```\n"))],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 30,
    });
    a.open_file(root.join(A));
    a.focus_on(Focus::Note);
    // A row of the wrap after the first: the first row starts the line itself.
    let bar_rows: Vec<usize> = rows(&a)
        .iter()
        .enumerate()
        .filter(|(_, row)| row.starts_with(' ') && row.trim_start().starts_with('│'))
        .map(|(i, _)| i)
        .collect();
    let row = *bar_rows.get(1).unwrap_or_else(|| {
        panic!(
            "a wrapped row that starts with spaces and a bar: {:#?}",
            rows(&a)
        )
    });
    let col = rows(&a)[row].chars().position(|c| c == '│').unwrap();
    a.reader(read::Msg::Place { row, col });
    key(&mut a, KeyCode::Char('i'));
    let e = a.docs.writer().editor();
    assert_eq!(
        e.lines[e.row].chars().nth(e.col),
        Some('│'),
        "the write cursor on the bar: {}, {}",
        e.row,
        e.col
    );
    let _ = fs::remove_dir_all(&root);
}

// DOC-7, BUDGET-1: a move of the cursor to another line in write mode renders again only the
// blocks that hold the old and the new cursor line, not the document.
#[tokio::test]
async fn a_line_move_in_write_mode_renders_two_blocks() {
    let body: String = (0..200)
        .map(|n| format!("paragraph {n} of the note\n\n"))
        .collect();
    let root = repo("doc-text-write-blocks", &[(A, &format!("# A\n\n{body}"))]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 30,
    });
    a.open_file(root.join(A));
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    key(&mut a, KeyCode::Down);
    let before = blocks_made(&a);
    key(&mut a, KeyCode::Down);
    key(&mut a, KeyCode::Down);
    let made = blocks_made(&a) - before;
    assert!(
        (1..=4).contains(&made),
        "two moves render one to two blocks each: {made}"
    );
    let before = blocks_made(&a);
    a.send(Msg::Tick);
    assert_eq!(blocks_made(&a), before, "a tick renders no block");
    let _ = fs::remove_dir_all(&root);
}

// DOC-7, MODEL-7, BUDGET-1: the rows of write mode come from the model: each ask of the same text,
// from the fit, the keys and the draw, renders no block and takes no whole text; a move of the
// cursor in its line renders nothing; a new version renders the block of the cursor line.
#[tokio::test]
async fn the_rows_of_write_mode_are_found_with_no_render() {
    let (root, mut a) = long_note_in_write_mode("doc-text-write-memo");
    typ(&mut a, "x");
    let written = |a: &Driver| {
        ui::write_plan(
            a,
            editor::Pass::Front,
            ui::layout(a, editor::Pass::Front)
                .editor_area()
                .expect("write mode shows"),
        )
    };
    let made = blocks_made(&a);
    let plan = written(&a);
    draw(&mut a, 80, 50);
    key(&mut a, KeyCode::Left);
    let again = written(&a);
    assert_eq!(blocks_made(&a), made, "no block renders");
    assert_eq!(again.vx + 1, plan.vx, "the cursor moved in its row");
    typ(&mut a, "y");
    assert!(blocks_made(&a) > made, "a new version renders its block");
    let _ = fs::remove_dir_all(&root);
}

// BUDGET-1, DOC-7: a found result of write mode, and a move of the cursor, hash no line of the
// editor: the rows, the head of the note with its tags, and the fit find their results by the
// version of the editor, not by a hash of the text. A found result, and a move in the line with
// its draw, hash no text in the size of the note at all.
#[tokio::test]
async fn write_mode_hashes_no_line_of_the_editor_on_a_hit_or_a_move() {
    let (root, mut a) = long_note_in_write_mode("doc-text-write-no-hash");
    typ(&mut a, "x #tag");
    draw(&mut a, 80, 50);
    let size = a.docs.writer().editor().text().len();
    let (lines, bytes) = (ui::lines_hashed(), ui::bytes_hashed());
    let area = ui::layout(&a, editor::Pass::Front)
        .editor_area()
        .expect("write mode shows");
    let _ = ui::write_plan(&a, editor::Pass::Front, area);
    let small = |what: &str| {
        assert!(
            ui::bytes_hashed() - bytes < size / 8,
            "{what} hashes no text of the size of the note"
        )
    };
    small("a found result");
    for code in [KeyCode::Left, KeyCode::Left, KeyCode::Right] {
        key(&mut a, code);
        draw(&mut a, 80, 50);
        small(&format!("the move {code:?} and its draw"));
    }
    for code in [KeyCode::Down, KeyCode::Up] {
        key(&mut a, code);
        draw(&mut a, 80, 50);
    }
    assert_eq!(
        ui::lines_hashed(),
        lines,
        "the moves and their draws hash no line of the editor"
    );
    let _ = fs::remove_dir_all(&root);
}

// DOC-9, DOC-12: `a_document_of_each_size_opens_through_one_command`: with a note open, the open of
// a file of 1 KB, and in a second run of 20 MB, gives the same one command, which reads the file,
// and the model keeps the first note until its answer comes; the answer opens the file.
#[tokio::test]
async fn a_document_of_each_size_opens_through_one_command() {
    const BIG: &str = "big/b.md";
    let mut asked = Vec::new();
    for (run, size) in [1_000usize, 20_000_000].into_iter().enumerate() {
        let big: String = "a line of the big file\n".repeat(size / 23 + 1);
        let root = repo(
            &format!("doc-text-open-{run}"),
            &[
                (A, "# A\n\nthe first note\n"),
                (BIG, &format!("# B\n\n{big}")),
            ],
        );
        let mut a = app(&root);
        a.send(Msg::Resize {
            width: 80,
            height: 30,
        });
        a.open_file(root.join(A));
        a.tick();
        a.alone(|app, cmds| files::open_file(app, cmds, root.join(BIG)));
        let opens: Vec<(String, bool)> = a
            .waiting()
            .iter()
            .filter_map(|c| match c {
                core_app::Cmd::Docs(docs::Cmd::Library(library::Cmd::OpenDocument {
                    path,
                    text,
                    ..
                })) => Some((path.display().to_string(), text.is_none())),
                _ => None,
            })
            .collect();
        assert_eq!(
            opens,
            [(root.join(BIG).display().to_string(), true)],
            "one command reads B"
        );
        asked.push(opens.len());
        assert_eq!(
            a.docs.library_view().current,
            Some(&root.join(A)),
            "the model keeps the first note"
        );
        // The answer of the small file opens it; the big one is not wrapped in a test.
        if run == 0 {
            a.tick();
            assert_eq!(
                a.docs.library_view().current,
                Some(&root.join(BIG)),
                "the answer opens B"
            );
        }
        let _ = fs::remove_dir_all(&root);
    }
    assert_eq!(asked, [1, 1], "the same command for each size");
}

// DOC-9: the open wraps each block of a markdown file and of a code file once, at the width of
// the read view, in a narrow and in a wide terminal: the model wraps none of them again.
#[tokio::test]
async fn an_open_wraps_each_block_once() {
    let code: String = (0..30).map(|i| format!("let x{i} = {i};\n")).collect();
    let prose = "# B\n\none\n\n- two\n- three\n\nfour\n".to_string();
    for (run, (file, text, is_code)) in [("src/x.rs", code, true), ("other/b.md", prose, false)]
        .into_iter()
        .enumerate()
    {
        for width in [70u16, 200] {
            let root = repo(
                &format!("doc-text-open-once-{run}-{width}"),
                &[(A, "# A\n\nthe first note\n"), (file, &text)],
            );
            let mut a = app(&root);
            a.send(Msg::Resize { width, height: 30 });
            a.open_file(root.join(A));
            a.tick();
            a.open_file(root.join(file));
            a.tick();
            assert_eq!(a.docs.library_view().current, Some(&root.join(file)));
            let mut fresh = if is_code {
                markdown::Kept::code("rs")
            } else {
                markdown::Kept::new(true)
            };
            fresh.update(&markdown::plain(&text), 40, None);
            assert_eq!(
                a.docs.writer().renders(),
                fresh.renders(),
                "{file} at {width}: each block once"
            );
            let _ = fs::remove_dir_all(&root);
        }
    }
}

// DOC-8, DOC-9, DOC-16, BUDGET-1: the views of a code file draw their window from the lines of
// the model, each styled from the state of the highlight at its start: the first draw renders no
// whole file, write mode styles the lines of the window only, and a typed key renders its line
// and no other.
#[tokio::test]
async fn a_key_in_a_code_file_renders_only_its_line() {
    let code: String = (0..500)
        .map(|i| format!("fn f{i}() {{\n    let s = \"/* {i}\"; // a note\n}}\n"))
        .collect();
    let root = repo(
        "doc-text-code-key",
        &[(A, "# A\n\nthe first note\n"), ("src/x.rs", &code)],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 120,
        height: 50,
    });
    a.open_file(root.join(A));
    a.tick();
    a.open_file(root.join("src/x.rs"));
    a.tick();
    let screen = draw(&mut a, 120, 50);
    assert!(
        screen.iter().any(|r| r.contains("fn f1() {")),
        "{screen:#?}"
    );
    let read = a.docs.writer().renders();
    assert!(
        read <= 200,
        "read mode renders no whole file of 1,500 lines: {read}"
    );
    a.focus_on(Focus::Note);
    let made = blocks_made(&a);
    key(&mut a, KeyCode::Char('i'));
    key(&mut a, KeyCode::Down);
    draw(&mut a, 120, 50);
    let window = blocks_made(&a) - made;
    assert!(
        window <= 160,
        "write mode renders the lines of the window at most, read mode rendered them already: {window}"
    );
    let (renders, lives) = (a.docs.writer().renders(), a.docs.writer().live_renders());
    typ(&mut a, "x");
    draw(&mut a, 120, 50);
    assert_eq!(
        a.docs.writer().renders() - renders,
        1,
        "the model renders the changed line only"
    );
    assert_eq!(
        a.docs.writer().live_renders() - lives,
        1,
        "and the changed line live once"
    );
    let _ = fs::remove_dir_all(&root);
}

// DOC-9, BUDGET-1: an open at a line of the file puts the cursor there from the rows of the
// model: the loop of the UI renders no rows of the document.
#[tokio::test]
async fn an_open_at_a_line_renders_no_rows_on_the_loop() {
    let long: String = (0..60).map(|i| format!("line {i}\n\n")).collect();
    let root = repo(
        "doc-text-open-line",
        &[
            (A, "# A\n\nthe first note\n"),
            ("other/b.md", &format!("# B\n\n{long}")),
        ],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 30,
    });
    a.open_file(root.join(A));
    a.tick();
    open_step(&mut a, "other/b.md", Some(80));
    a.tick();
    assert_eq!(
        a.docs.library_view().current,
        Some(&root.join("other/b.md"))
    );
    assert!(
        a.docs.writer().view().row() > 20,
        "the cursor at the line: {}",
        a.docs.writer().view().row()
    );
    let _ = fs::remove_dir_all(&root);
}

// DOC-9: the blocks that the open built come to the model, and the model wraps no block of them
// again: the blocks of the answer here were wrapped at two widths, and they keep that count.
#[tokio::test]
async fn the_model_takes_the_blocks_of_the_open() {
    let root = repo(
        "doc-text-open-blocks",
        &[
            (A, "# A\n\nthe first note\n"),
            (B, "# B\n\none\n\n- two\n- three\n\nfour\n"),
        ],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 30,
    });
    a.open_file(root.join(A));
    a.tick();
    a.alone(|app, cmds| files::open_file(app, cmds, root.join(B)));
    let (ticket, width) = a
        .waiting()
        .iter()
        .find_map(|c| match c {
            core_app::Cmd::Docs(docs::Cmd::Library(library::Cmd::OpenDocument {
                ticket,
                wrap,
                ..
            })) => Some((*ticket, wrap.width(""))),
            _ => None,
        })
        .expect("the open asks for one command");
    let body = fs::read_to_string(root.join(B)).unwrap();
    let mut kept = markdown::Kept::new(true);
    kept.update(&markdown::plain(&body), width / 2, None);
    kept.update(&markdown::plain(&body), width, None);
    let made = kept.renders();
    a.send(Msg::docs(library::News::Opened {
        ticket,
        path: root.join(B),
        read: None,
        kept: Some(Box::new(kept)),
        refused: None,
    }));
    assert_eq!(
        a.docs.library_view().current,
        Some(&root.join(B)),
        "the answer opens B"
    );
    assert_eq!(a.docs.writer().renders(), made, "no block is wrapped again");
    let _ = fs::remove_dir_all(&root);
}

// DOC-12: write mode that starts while another file opens is on the document that shows, and the
// open does not come after it.
#[tokio::test]
async fn write_mode_while_a_file_opens_keeps_the_shown_document() {
    let root = repo(
        "doc-text-open-write",
        &[
            (A, "# A\n\nthe first note\n"),
            (B, "# B\n\nthe second note\n"),
        ],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 30,
    });
    a.open_file(root.join(A));
    a.tick();
    a.focus_on(Focus::Note);
    a.alone(|app, cmds| files::open_file(app, cmds, root.join(B)));
    key(&mut a, KeyCode::Char('i'));
    a.tick();
    assert_eq!(
        (a.docs.writer().path(), a.docs.library_view().current),
        (Some(&root.join(A)), Some(&root.join(A))),
        "write mode and the open document are A"
    );
    assert_eq!(
        a.docs.library_view().opening,
        None,
        "the open of B is dropped"
    );
    let _ = fs::remove_dir_all(&root);
}

/// The screen at `after` the time of the model, as text, and its buffer.
fn screen_at(a: &mut Driver, after: Duration) -> (String, Buffer) {
    let mut term = ratatui::Terminal::new(TestBackend::new(100, 30)).unwrap();
    let at = clock::at(a.now.instant + after);
    term.draw(|f| drop(a.draw_alone(f, at))).unwrap();
    let buffer = term.backend().buffer().clone();
    (
        buffer.content().iter().map(|c| c.symbol()).collect(),
        buffer,
    )
}

// DOC-13: while a document loads for more than 100 ms, its name shimmers: the same text, in a
// style that changes with the time; the screen draws frames for it while no message comes.
#[tokio::test]
async fn the_name_of_a_document_that_loads_shimmers() {
    const BIG: &str = "big/loads.md";
    let root = repo(
        "doc-text-shimmer",
        &[(A, "# A\n\nthe first note\n"), (BIG, "# Loads\n\ntext\n")],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 100,
        height: 30,
    });
    a.open_file(root.join(A));
    a.tick();
    a.step(|app, _| info::flash(app, "a message"));
    a.alone(|app, cmds| files::open_file(app, cmds, root.join(BIG)));
    let ms = Duration::from_millis;
    assert!(
        !screen_at(&mut a, ms(50)).0.contains(BIG),
        "no name before 100 ms"
    );
    assert!(
        screen_at(&mut a, ms(150))
            .0
            .contains(&format!("{BIG} · a message")),
        "the name shows before a message"
    );
    let ((first, one), (second, two)) = (screen_at(&mut a, ms(150)), screen_at(&mut a, ms(330)));
    assert!(first.contains(BIG), "the name after 100 ms");
    assert_eq!(first, second, "the same text");
    assert_ne!(one, two, "the style moves with the time");
    assert!(wake::frame_wait(&a).is_some(), "frames while it loads");
    for after in [99, 150] {
        let _ = a.commands_of(Msg::Tick, clock::at(a.now.instant + ms(after)));
        assert_eq!(
            wake::frame_wait(&a),
            Some(ms(60)),
            "a frame each 60 ms after a message at {after} ms, not a loop"
        );
    }
    a.tick();
    assert_eq!(a.docs.library_view().opening, None, "the answer came");
    assert!(wake::frame_wait(&a).is_none(), "no frames after the answer");
    let _ = fs::remove_dir_all(&root);
}

// DOC-14, BUDGET-1: a new width while a document loads asks for a new wrap, with a new ticket,
// once the width stays for a while: a run of widths asks once. The cursor moves on the rows that
// show, of the new width, until the answer comes.
#[tokio::test]
async fn a_new_width_while_a_document_loads_asks_for_a_new_wrap() {
    const LOADS: &str = "big/loads.md";
    let long: String = (0..40)
        .map(|i| format!("line {i} {}\n\n", "word ".repeat(20)))
        .collect();
    let root = repo(
        "doc-text-rewrap",
        &[(A, &format!("# A\n\n{long}")), (LOADS, "# Loads\n\ntext\n")],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 120,
        height: 30,
    });
    a.open_file(root.join(A));
    a.tick();
    a.alone(|app, cmds| files::open_file(app, cmds, root.join(LOADS)));
    let open = |cmds: &[core_app::Cmd]| {
        cmds.iter().find_map(|c| {
            if let core_app::Cmd::Docs(docs::Cmd::Library(library::Cmd::OpenDocument {
                ticket,
                wrap,
                ..
            })) = c
            {
                Some((*ticket, wrap.width("")))
            } else {
                None
            }
        })
    };
    let (first, wide) = open(a.waiting()).expect("the open");
    let start = a.now.instant;
    let at = |ms: u64| clock::at(start + Duration::from_millis(ms));
    let asked: Vec<_> = [(90u16, 10u64), (80, 20), (70, 30)]
        .into_iter()
        .filter_map(|(width, ms)| open(&a.commands_of(Msg::Resize { width, height: 30 }, at(ms))))
        .collect();
    assert!(
        asked.is_empty(),
        "no ask while the width changes: {asked:?}"
    );
    assert_eq!(
        open(&a.commands_of(
            Msg::Resize {
                width: 70,
                height: 20
            },
            at(60)
        )),
        None,
        "another height asks for no wrap"
    );
    let (again, narrow) =
        open(&a.commands_of(Msg::Tick, at(200))).expect("one new wrap once the width stays");
    assert!(
        again > first && narrow < wide,
        "a new ticket at the new width: {first} {wide} → {again} {narrow}"
    );
    the_cursor_moves_on_the_rows_that_show(&mut a, &root, narrow);
    let _ = fs::remove_dir_all(&root);
}

/// Until the answer of the new wrap comes, the cursor moves on the rows that show, of the new
/// width `narrow`, in the document `A`.
fn the_cursor_moves_on_the_rows_that_show(a: &mut Driver, root: &Path, narrow: usize) {
    let shown = fit::shown(a, editor::Pass::Front).text.to_vec();
    let row = a.docs.writer().view().row();
    key(a, KeyCode::Down);
    assert_eq!(
        a.docs.library_view().current,
        Some(&root.join(A)),
        "the answer of the old wrap does not open it"
    );
    assert_eq!(
        a.docs.writer().view().row(),
        row + 1,
        "the cursor moves on the rows that show"
    );
    let scroll = a.docs.writer().view().scroll();
    assert!(
        shown[scroll..(scroll + 20).min(shown.len())]
            .iter()
            .all(|r| r.chars().count() <= narrow + 4),
        "the rows that show have the new width"
    );
}

/// The rows of a new parse of the text of the editor at the width of write mode, with no line as
/// source.
fn fresh_rows(a: &Driver) -> Vec<String> {
    let src = markdown::plain(&a.docs.writer().editor().lines.join("\n"));
    let width = fit::text_width(a);
    let r = markdown::render_live(&src, width, &theme::THEMES[0], None);
    r.lines
        .iter()
        .map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect())
        .collect()
}

// DOC-2, DOC-7: in write mode the model keeps the rows of the document too, from the text of the
// editor at the width of write mode: a typed char renders one or two blocks again, not the
// document, and its rows are in the model; a new width renders the rows of the screen again.
#[tokio::test]
async fn write_mode_keeps_the_rows_in_the_model() {
    // Lines longer than the write column: the rows show the width of the model.
    let paragraphs: String = (0..200)
        .map(|i| {
            format!(
                "paragraph {i}{} {}\n\n",
                "x".repeat(i % 7),
                "words enough to wrap ".repeat(6)
            )
        })
        .collect();
    let root = repo(
        "doc-text-write-rows",
        &[(A, &format!("# A\n\n{paragraphs}"))],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 30,
    });
    a.open_file(root.join(A));
    a.tick();
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    let before = a.docs.writer().renders();
    typ(&mut a, "xyz ");
    let made = a.docs.writer().renders() - before;
    assert!(
        (4..=8).contains(&made),
        "each typed char renders one or two blocks: {made}"
    );
    let screen = 30;
    assert_eq!(
        kept(&a).text.to_vec()[..screen],
        fresh_rows(&a)[..screen],
        "the rows of the text of the editor"
    );
    assert!(
        kept(&a).text.iter().any(|r| r.contains("xyz")),
        "the typed chars are in the rows"
    );
    key(&mut a, KeyCode::Down);
    assert_eq!(
        a.docs.writer().renders() - before,
        made,
        "a move renders nothing"
    );
    a.send(Msg::Resize {
        width: 60,
        height: 30,
    });
    let (rows, fresh) = (kept(&a).text.to_vec(), fresh_rows(&a));
    assert_eq!(
        rows[..screen],
        fresh[..screen],
        "the rows of the screen at the new width"
    );
    let _ = fs::remove_dir_all(&root);
}

// DOC-14, BUDGET-1: a code file that loads in a pane wider than its code width asks for no new
// wrap when the pane gets another width that is still wider.
#[tokio::test]
async fn a_wide_code_pane_asks_for_no_new_wrap() {
    let root = repo(
        "doc-text-rewrap-code",
        &[
            (A, "# A\n\nthe first note\n"),
            ("src/x.rs", "fn main() {}\n"),
        ],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 220,
        height: 30,
    });
    a.open_file(root.join(A));
    a.tick();
    a.alone(|app, cmds| files::open_file(app, cmds, root.join("src/x.rs")));
    let start = a.now.instant;
    let at = |ms: u64| clock::at(start + Duration::from_millis(ms));
    let _ = a.commands_of(
        Msg::Resize {
            width: 200,
            height: 30,
        },
        at(10),
    );
    let asked = a.commands_of(Msg::Tick, at(400));
    assert!(
        !asked.iter().any(|c| matches!(
            c,
            core_app::Cmd::Docs(docs::Cmd::Library(library::Cmd::OpenDocument { .. }))
        )),
        "the same code column asks nothing"
    );
    let _ = fs::remove_dir_all(&root);
}

/// A note of 10,000 lines of short paragraphs, in write mode on a screen of 50 rows, with the
/// cursor on the blank line in the fifth row of the screen.
fn long_note_in_write_mode(name: &str) -> (PathBuf, Driver) {
    let paragraphs: String = (0..5000).map(|i| format!("paragraph {i}\n\n")).collect();
    let root = repo(name, &[(A, &format!("# A\n\n{paragraphs}"))]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 50,
    });
    a.open_file(root.join(A));
    a.tick();
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    for _ in 0..4 {
        key(&mut a, KeyCode::Down);
    }
    if !a.docs.writer().editor().lines[a.docs.writer().editor().row].is_empty() {
        key(&mut a, KeyCode::Down);
    }
    assert_eq!(
        a.docs.writer().editor().lines[a.docs.writer().editor().row],
        "",
        "the cursor on a blank line"
    );
    (root, a)
}

/// The rows of the document that the model keeps: the geometry of read mode, the rows of the blocks
/// of write mode, which has no geometry.
fn kept(a: &Driver) -> Rc<editor::Geometry> {
    let d = a
        .docs
        .writer()
        .document()
        .expect("the model keeps the rows");
    if a.docs.writer().mode() != Mode::Write {
        return Rc::clone(d.geometry());
    }
    let head = d.head_rows();
    let text = d.head().iter().cloned().chain(d.kept().text()).collect();
    let rows = d.kept().rows().iter().map(|r| r + head).collect();
    let code = iter::repeat_n(false, head)
        .chain(d.kept().code_rows())
        .collect();
    Rc::new(editor::Geometry {
        text,
        rows,
        code,
        head,
        ..Default::default()
    })
}

// DOC-10: a code fence opened in the fifth row of the screen makes the rows of the screen code;
// only the blocks of the screen and the margin render, and `update` asks for no command.
#[tokio::test]
async fn an_open_fence_parses_only_the_visible_part() {
    let (root, mut a) = long_note_in_write_mode("doc-text-open-fence");
    let before = a.docs.writer().renders();
    typ(&mut a, "``");
    let at = a.now;
    let cmds = a.commands_of(
        Msg::Key(KeyEvent::new(KeyCode::Char('`'), event::KeyModifiers::NONE)),
        at,
    );
    let row = a.docs.writer().editor().row;
    assert_eq!(a.docs.writer().editor().lines[row], "```");
    let made = a.docs.writer().renders() - before;
    assert!(
        made <= 60,
        "only the blocks of the screen and the margin render, about 50: {made}"
    );
    let rows = kept(&a);
    assert!(
        rows.code.to_vec()[rows.rows[row + 1]..50]
            .iter()
            .all(|c| *c),
        "the rows of the screen are code"
    );
    assert!(cmds.is_empty(), "no command: {cmds:?}");
    // Page downs bring the bottom of the screen near the blocks that are not current: the blocks of
    // the screen and the margin render at once, and no command goes out (DOC-25).
    for page in 0..3 {
        let before = a.docs.writer().renders();
        let at = a.now;
        let cmds = a.commands_of(
            Msg::Key(KeyEvent::new(KeyCode::PageDown, event::KeyModifiers::NONE)),
            at,
        );
        assert!(cmds.is_empty(), "page {page}: no command: {cmds:?}");
        let made = a.docs.writer().renders() - before;
        assert!(
            made <= 60,
            "page {page}: the blocks that come into the screen and the margin: {made}"
        );
        let (scroll, d) = (
            a.docs.writer().view().scroll(),
            a.docs.writer().document().expect("the model"),
        );
        let body = scroll.saturating_sub(d.head_rows())..scroll + 50 - d.head_rows();
        assert!(
            d.kept().current_in(body.clone()),
            "page {page}: the rows of the screen are current: {body:?}"
        );
        assert!(
            kept(&a).code.to_vec()[body].iter().all(|c| *c),
            "page {page}: the rows of the screen are code"
        );
    }
    let _ = fs::remove_dir_all(&root);
}

// DOC-17, DOC-18, DOC-26: a code fence opened, and closed again under its opener, renders no block
// of the tail: the tail has the rows that it had before, and the rows are the ones of a new parse.
#[tokio::test]
async fn a_closed_fence_keeps_the_rows_of_the_tail() {
    let (root, mut a) = long_note_in_write_mode("doc-text-closed-fence");
    let shown = kept(&a);
    typ(&mut a, "```");
    let opened = a.docs.writer().renders();
    // The paragraph under the opener goes into the fence, two lines of code come after it, and a
    // typed fence closes it.
    for code in [KeyCode::Down, KeyCode::End] {
        key(&mut a, code);
    }
    for line in ["let a = 1;", "let b = 2;", "```"] {
        key(&mut a, KeyCode::Enter);
        typ(&mut a, line);
    }
    let row = a.docs.writer().editor().row;
    assert_eq!(
        a.docs.writer().editor().lines[row - 4..=row],
        ["```", "paragraph 2", "let a = 1;", "let b = 2;", "```"],
        "the fence is closed under its opener"
    );
    let made = a.docs.writer().renders() - opened;
    assert!(
        made <= 30,
        "about a block for each of the 26 keys, no block of the tail: {made}"
    );
    let rows = kept(&a);
    let tail = shown.text.len() - 200;
    assert_eq!(
        rows.text.to_vec()[rows.text.len() - tail..],
        shown.text.to_vec()[shown.text.len() - tail..],
        "the tail has the rows of before"
    );
    assert_eq!(rows.text, fresh_rows(&a), "the rows of a new parse");
    let _ = fs::remove_dir_all(&root);
}

// DOC-2, DOC-7, BUDGET-1: in write mode no reader takes the rows of the whole document: typed
// chars and their draw put no geometry together; read mode after them gets the rows that the
// read view draws.
#[tokio::test]
async fn a_key_in_write_mode_makes_no_geometry() {
    let (root, mut a) = long_note_in_write_mode("doc-text-no-geometry");
    let before = a.docs.writer().geometries();
    typ(&mut a, "xyz");
    draw(&mut a, 80, 50);
    key(&mut a, KeyCode::Down);
    draw(&mut a, 80, 50);
    assert_eq!(
        a.docs.writer().geometries(),
        before,
        "no geometry in write mode"
    );
    key(&mut a, KeyCode::Esc);
    a.tick();
    draw(&mut a, 80, 50);
    read_view_is(
        &a,
        &kept(&a).text.to_vec(),
        "read mode has the rows that the read view draws",
    );
    assert!(
        a.docs.writer().geometries() > before,
        "read mode makes its geometry"
    );
    let _ = fs::remove_dir_all(&root);
}

// DOC-2, DOC-17 (D16-2): a code fence opened in write mode, then `esc`: read mode keeps the rows of
// the whole document in the model, the rows that the read view draws.
#[tokio::test]
async fn read_mode_after_an_open_fence_keeps_the_rows_that_it_draws() {
    let (root, mut a) = long_note_in_write_mode("doc-text-read-after-fence");
    typ(&mut a, "```");
    key(&mut a, KeyCode::Esc);
    a.tick();
    let model = a
        .docs
        .writer()
        .document()
        .expect("the model keeps the rows")
        .geometry()
        .text
        .to_vec();
    read_view_is(&a, &model, "the rows that the read view draws");
    let _ = fs::remove_dir_all(&root);
}

/// A note of 10,000 lines of short paragraphs in read mode on a screen of 50 rows, with a recap
/// in its head or not.
fn long_note_with_recap(name: &str, recap: bool) -> (PathBuf, Driver) {
    let paragraphs: String = (0..5000).map(|i| format!("paragraph {i}\n\n")).collect();
    let root = repo(name, &[(A, &format!("# A\n\n{paragraphs}"))]);
    if recap {
        let recap = Recap {
            text: "- Decides: the hall.".into(),
            of_hash: String::new(),
            of_text: String::new(),
            at: chrono::Local::now(),
            auto: true,
        };
        saved(&root, |s| s.file(A).recap = Some(recap));
    }
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 50,
    });
    a.open_file(root.join(A));
    a.tick();
    a.focus_on(Focus::Note);
    (root, a)
}

// DOC-10, BUDGET-1: write mode of a note of 10,000 lines styles only the blocks of the window, the
// screen and a screen above and below it: the start of write mode renders the blocks of about three
// screens, not the 5,000 of the note; a typed key with its draw renders the block of the cursor,
// and reads and hashes no line outside the window, also with a recap in the head (D18-3).
#[tokio::test]
async fn write_mode_renders_and_reads_only_the_window() {
    let (root, mut a) = long_note_with_recap("doc-text-write-window", true);
    let made = blocks_made(&a);
    key(&mut a, KeyCode::Char('i'));
    draw(&mut a, 80, 50);
    let opened = blocks_made(&a) - made;
    assert!(
        opened <= 80,
        "the blocks of three screens of 50 rows, two rows each: {opened}"
    );
    for _ in 0..5 {
        key(&mut a, KeyCode::Down);
    }
    if a.docs.writer().editor().lines[a.docs.writer().editor().row].is_empty() {
        key(&mut a, KeyCode::Down);
    }
    draw(&mut a, 80, 50);
    let size = a.docs.writer().editor().text().len();
    let (made, bytes) = (blocks_made(&a), ui::bytes_hashed());
    typ(&mut a, "x");
    let screen = draw(&mut a, 80, 50);
    assert!(
        screen.iter().any(|row| row.contains("RECAP")),
        "the head has the recap: {screen:#?}"
    );
    let row = a.docs.writer().editor().row;
    let line = a.docs.writer().editor().lines[row].clone();
    assert!(
        line.starts_with("xparagraph "),
        "the char typed at the start of a paragraph: {line}"
    );
    let area = ui::layout(&a, editor::Pass::Front)
        .editor_area()
        .expect("write mode shows");
    let plan = ui::write_plan(&a, editor::Pass::Front, area);
    let y = usize::from(plan.col.y) + plan.vrow - a.docs.writer().view().scroll();
    assert!(
        screen[y].contains(&line),
        "the typed text on the row of the cursor {y}: {screen:#?}"
    );
    let made = blocks_made(&a) - made;
    assert!(
        made <= 2,
        "the block of the cursor line, and its live render: {made}"
    );
    let bytes = ui::bytes_hashed() - bytes;
    assert!(
        bytes < size / 8,
        "the hashes read the window, not the note: {bytes} of {size}"
    );
    let _ = fs::remove_dir_all(&root);
}

// DOC-10, BUDGET-1: read mode of a note of 10,000 lines draws the window from the blocks of the
// model: the first draw renders the blocks of about three screens, not the 5,000 of the note, puts
// no render of the whole note together, copies no row outside the window, and colors only the rows
// of the window; a move of the cursor with its draw renders no block and hashes no text in the size
// of the note, also with a recap in the head (D19-3), and a page down renders only the blocks that
// come into the window.
#[tokio::test]
async fn read_mode_draws_only_the_window() {
    let (root, mut a) = long_note_with_recap("doc-text-read-window", true);
    let made = blocks_made(&a);
    let screen = draw(&mut a, 80, 50).join("\n");
    assert!(screen.contains("paragraph 1"), "the note shows: {screen}");
    let opened = blocks_made(&a) - made;
    assert!(
        opened <= 80,
        "the blocks of three screens of 50 rows, two rows each: {opened}"
    );
    let area = ui::layout(&a, editor::Pass::Front)
        .note_area()
        .expect("the note pane shows");
    let plan = ui::read_plan(&a, editor::Pass::Front, area);
    let shown = plan.shown.expect("the read view shows the note");
    assert!(
        shown.lines.len() <= 3 * usize::from(plan.col.height),
        "the rows of the window: {}",
        shown.lines.len()
    );
    read_view_is(
        &a,
        &kept(&a).text.to_vec(),
        "the window has the rows of the model",
    );
    assert!(screen.contains("RECAP"), "the head has the recap: {screen}");
    let colored = ui::rows_colored();
    view_alone(&a, 80, 50);
    let colored = ui::rows_colored() - colored;
    assert!(
        colored <= 3 * 50,
        "a draw colors the rows of the window, not the 10,000 of the note: {colored}"
    );
    let (made, bytes, size) = (
        blocks_made(&a),
        ui::bytes_hashed(),
        a.docs.writer().editor().text().len(),
    );
    key(&mut a, KeyCode::Down);
    draw(&mut a, 80, 50);
    assert_eq!(
        blocks_made(&a),
        made,
        "a move of the cursor renders no block"
    );
    let bytes = ui::bytes_hashed() - bytes;
    assert!(
        bytes < size / 8,
        "a move and its draw hash no text in the size of the note: {bytes} of {size}"
    );
    for _ in 0..3 {
        let (made, scroll) = (blocks_made(&a), a.docs.writer().view().scroll());
        key(&mut a, KeyCode::PageDown);
        let screen = draw(&mut a, 80, 50);
        assert!(a.docs.writer().view().scroll() > scroll, "the page moves");
        let came = blocks_made(&a) - made;
        assert!(
            came <= 26,
            "the blocks of the rows that come into the window: {came}"
        );
        let model = kept(&a).text.to_vec();
        let first = model[a.docs.writer().view().scroll()..]
            .iter()
            .find(|row| !row.is_empty())
            .expect("a row of text");
        assert!(
            screen.iter().any(|row| row.contains(first.as_str())),
            "the screen of the scroll shows {first}: {screen:#?}"
        );
    }
    let _ = fs::remove_dir_all(&root);
}

// DOC-7, DOC-10, BUDGET-1: a move of the cursor to another line in the window renders at most two
// blocks, the block that it leaves and the block that it enters, and reads and hashes only the
// lines of the window, not the 10,000 of the note (D18-4).
#[tokio::test]
async fn a_move_in_the_window_renders_at_most_two_blocks() {
    let (root, mut a) = long_note_in_write_mode("doc-text-window-moves");
    draw(&mut a, 80, 50);
    let size = a.docs.writer().editor().text().len();
    for _ in 0..12 {
        let (before, bytes) = (blocks_made(&a), ui::bytes_hashed());
        key(&mut a, KeyCode::Down);
        draw(&mut a, 80, 50);
        let made = blocks_made(&a) - before;
        assert!(made <= 2, "a move renders two blocks at most: {made}");
        let bytes = ui::bytes_hashed() - bytes;
        assert!(
            bytes < size / 8,
            "a move hashes the window, not the note: {bytes} of {size}"
        );
    }
    let _ = fs::remove_dir_all(&root);
}

/// The view alone draws the screen of `a`, with no message and no fit before it.
fn view_alone(a: &Driver, w: u16, h: u16) -> Vec<String> {
    let mut term = ratatui::Terminal::new(TestBackend::new(w, h)).unwrap();
    term.draw(|f| drop(a.draw_alone(f, clock::at(Instant::now()))))
        .unwrap();
    let buf = term.backend().buffer();
    (0..h)
        .map(|y| {
            (0..w)
                .map(|x| buf[(x, y)].symbol().to_string())
                .collect::<String>()
        })
        .collect()
}

// MODEL-7, DOC-7, VIEW-1, VIEW-4: a draw of write mode renders nothing, in the note pane and in the
// float: the model rendered the blocks and the live block of the cursor line, and the view colors
// their rows; no key of write mode takes the whole text into the view.
#[tokio::test]
async fn a_draw_in_write_mode_renders_nothing() {
    let (root, mut a) = long_note_in_write_mode("doc-text-draw-renders-nothing");
    for keys in [
        &[KeyCode::Char('x')][..],
        &[KeyCode::Down, KeyCode::Down],
        &[KeyCode::Enter],
        &[KeyCode::Char('`'), KeyCode::Char('`'), KeyCode::Char('`')],
    ] {
        keys.iter().for_each(|k| key(&mut a, *k));
        let (made, colored) = (blocks_made(&a), ui::rows_colored());
        let screen = view_alone(&a, 80, 50);
        assert_eq!(
            blocks_made(&a),
            made,
            "the draw after {keys:?} renders no block"
        );
        let colored = ui::rows_colored() - colored;
        assert!(
            colored <= 50,
            "the draw after {keys:?} colors the rows of the screen: {colored}"
        );
        assert!(
            screen.iter().any(|row| row.contains("paragraph")),
            "the note shows: {screen:#?}"
        );
    }
    a.on_key(KeyEvent::new(KeyCode::Char('n'), event::KeyModifiers::ALT));
    assert!(a.docs.writer().float().is_some(), "the float is open");
    typ(&mut a, "Title");
    key(&mut a, KeyCode::Down);
    typ(&mut a, "a **float** line");
    let made = blocks_made(&a);
    let screen = view_alone(&a, 80, 50);
    assert_eq!(
        blocks_made(&a),
        made,
        "the draw of the float renders no block"
    );
    assert!(
        screen.iter().any(|row| row.contains("**float**")),
        "the float shows its text: {screen:#?}"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// DOC-26, MODEL-7: a code fence opened in write mode, and closed again by the enter after it
// (TEXT-7), renders no block of the screen the second time: the blocks after the fence, with the
// inks of their rows, come back from the blocks of earlier texts of the model, and the view styles
// none of them.
#[tokio::test]
async fn a_fence_opened_and_closed_again_finds_its_styled_blocks() {
    let (root, mut a) = long_note_in_write_mode("doc-text-fence-store");
    draw(&mut a, 80, 50);
    let made = blocks_made;
    let before = made(&a);
    typ(&mut a, "```");
    draw(&mut a, 80, 50);
    let opened = made(&a) - before;
    assert!(
        opened > 20,
        "the open fence renders the screen as code: {opened}"
    );
    let before = made(&a);
    key(&mut a, KeyCode::Enter);
    draw(&mut a, 80, 50);
    let row = a.docs.writer().editor().row;
    assert_eq!(
        a.docs.writer().editor().lines[row - 1..=row + 1],
        ["```", "", "```"],
        "the fence is closed"
    );
    let made = made(&a) - before;
    assert!(
        made <= 3,
        "the blocks of the fence, no block of the screen after it: {made}"
    );
    let _ = fs::remove_dir_all(&root);
}

/// Write mode of the whole text of the editor at the width of the column, rendered block by block
/// from the start as the view rendered it before the window: the rows of the text as plain text,
/// the words of each row, and the row of each source line.
fn whole_write(a: &Driver, width: usize) -> (Vec<String>, Vec<usize>, Vec<usize>) {
    use zendo::text::markdown::{Mark, render_block, render_live_blocks};
    let e = a.docs.writer().editor();
    let src: Vec<(String, Mark)> = e.lines.iter().map(|l| (l.clone(), Mark::None)).collect();
    let t = &theme::THEMES[0];
    let r = render_live_blocks(&src, Some(e.row), |part, at, raw| {
        Rc::new(render_block(part, width, t, at, raw))
    });
    (
        r.lines
            .iter()
            .map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect())
            .collect(),
        r.words,
        r.rows,
    )
}

/// The screen of write mode has the rows of write mode of the whole text, styled and wrapped, from
/// the row of the line of the cursor, and the words and the row of the word after the limit of the
/// whole (DOC-10, DOC-17, DOC-25). The rows above the window that are not rendered count as their
/// source lines, so the rows of the screen are the ones of the whole moved by the same rows.
fn write_screen_is_whole(a: &mut Driver, when: &str) {
    let screen = draw(a, a.screen.width, 50);
    let area = ui::layout(a, editor::Pass::Front)
        .editor_area()
        .expect("write mode shows");
    let plan = ui::write_plan(a, editor::Pass::Front, area);
    let (rows, words, line_rows) = whole_write(a, usize::from(plan.col.width));
    let (head, scroll, height) = (
        plan.shown.head.len(),
        a.docs.writer().view().scroll(),
        usize::from(plan.col.height),
    );
    let cursor = a.docs.writer().editor().row;
    let shift = plan
        .shown
        .line_row(cursor)
        .expect("the row of the cursor line") as isize
        - (head + line_rows[cursor]) as isize;
    let whole_row = |i: usize| {
        i.checked_add_signed(-shift)
            .filter(|&r| r >= head && r < head + rows.len())
    };
    for i in scroll.max(head)..scroll + height {
        let Some(at) = whole_row(i) else { continue };
        let row: String = plan
            .shown
            .row(i)
            .spans
            .iter()
            .map(|s| s.content.as_ref())
            .collect();
        assert_eq!(
            row,
            rows[at - head],
            "{when}: the row {i} is the row {at} of the whole: {screen:#?}"
        );
    }
    assert_eq!(
        plan.word_count,
        words.iter().sum::<usize>(),
        "{when}: the words of the whole"
    );
    let mut sum = 0;
    let over = words.iter().position(|n| {
        sum += n;
        sum > plan.word_limit
    });
    match over.map(|row| (row + head).saturating_add_signed(shift)) {
        Some(row) if (scroll..scroll + height).contains(&row) => assert_eq!(
            plan.over_limit,
            Some(row),
            "{when}: the row of the word after the limit"
        ),
        Some(row) if row < scroll => assert!(
            plan.over_limit.is_none_or(|row| row < scroll),
            "{when}: no red row on the screen: {:?}",
            plan.over_limit
        ),
        Some(_) => assert!(
            plan.over_limit.is_none_or(|row| row >= scroll + height),
            "{when}: no red row on the screen: {:?}",
            plan.over_limit
        ),
        None => assert_eq!(plan.over_limit, None, "{when}: no word after the limit"),
    }
}

/// A note `body` in write mode on a screen of 80 by 50, with the cursor on the line `row`.
fn write_mode_on(name: &str, body: &str, row: usize) -> (PathBuf, Driver) {
    let root = repo(name, &[(A, body)]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 50,
    });
    a.open_file(root.join(A));
    a.tick();
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    a.editor(EditorMsg::Cursor { row, col: 0 });
    draw(&mut a, 80, 50);
    (root, a)
}

// DOC-1, DOC-7 (D21-1): a line that the app sets in write mode, far from the cursor, shows in the
// rows of the model at the next draw, before any other change of the text: the change names its
// own row.
#[tokio::test]
async fn a_line_set_in_write_mode_shows_at_the_next_draw() {
    let paragraphs: String = (0..40)
        .map(|i| format!("paragraph {i} of the note\n\n"))
        .collect();
    let (root, mut a) = write_mode_on("doc-text-line-set", &format!("# A\n\n{paragraphs}"), 20);
    assert_eq!(a.docs.writer().editor().lines[6], "paragraph 2 of the note");
    a.editor(EditorMsg::Line {
        row: 6,
        text: "a line that the app set".into(),
    });
    let screen = draw(&mut a, 80, 50);
    assert!(
        screen.iter().any(|r| r.contains("a line that the app set"))
            && !screen.iter().any(|r| r.contains("paragraph 2 of")),
        "{screen:#?}"
    );
    let _ = fs::remove_dir_all(&root);
}

// DOC-10, DOC-17, DOC-25 (D18-1, D18-2): a paste longer than the margin shows styled, wrapped rows
// right after it, and the word count and the row of the word limit of the whole; a paste of code
// into a fence counts no word of it.
#[tokio::test]
async fn a_long_paste_shows_styled_rows_and_the_words() {
    let paragraphs: String = (0..200).map(|i| format!("paragraph {i}\n\n")).collect();
    let (root, mut a) = write_mode_on("doc-text-long-paste", &format!("# A\n\n{paragraphs}"), 7);
    let pasted: String = (0..200).map(|k| format!("## Pasted {k}\nA long pasted line {k} with **bold** words that wraps over the width of the column, and more words.\n")).collect();
    a.send(Msg::Paste(pasted));
    write_screen_is_whole(&mut a, "after the paste");
    let screen = draw(&mut a, 80, 50);
    assert!(
        !screen
            .iter()
            .any(|row| row.contains("## Pasted") || row.contains("**bold**")),
        "no row of source: {screen:#?}"
    );
    let _ = fs::remove_dir_all(&root);
    let (root, mut a) = write_mode_on(
        "doc-text-paste-in-fence",
        "# A\n\n```\nstart\n```\n\nthe end\n",
        3,
    );
    let code: String = (0..400)
        .map(|k| format!("let x{k} = some words of code {k};\n"))
        .collect();
    a.send(Msg::Paste(code));
    write_screen_is_whole(&mut a, "after the paste into the fence");
    let _ = fs::remove_dir_all(&root);
}

// DOC-17, DOC-25 (D18-1, D18-2): a resize from 80 to 70 columns keeps the blocks after the margin
// with their rows; six page downs show styled rows of the new width, and the words and the row of
// the word limit stay the ones of the whole.
#[tokio::test]
async fn a_resize_and_page_downs_show_styled_rows() {
    let pairs: String = (0..400).map(|k| format!("## Head {k}\n\nA paragraph {k} with **bold** words that wraps over the width of a narrow column.\n\n")).collect();
    let (root, mut a) = write_mode_on("doc-text-resize-pages", &format!("# A\n\n{pairs}"), 4);
    a.send(Msg::Resize {
        width: 70,
        height: 50,
    });
    write_screen_is_whole(&mut a, "after the resize");
    for k in 0..6 {
        key(&mut a, KeyCode::PageDown);
        write_screen_is_whole(&mut a, &format!("page down {k}"));
        let screen = draw(&mut a, 70, 50);
        assert!(
            screen.iter().filter(|row| row.contains("## Head")).count() <= 1,
            "page down {k}: no row of source but the cursor line: {screen:#?}"
        );
    }
    let _ = fs::remove_dir_all(&root);
}

// DOC-17 (D18-2): a fence typed at the top of a note of 10,000 words makes the rest code: the word
// count and the row of the word limit are the ones of the whole.
#[tokio::test]
async fn a_fence_at_the_top_gives_the_words_of_the_whole() {
    let paragraphs: String = (0..2000)
        .map(|i| format!("paragraph {i} has five words\n\n"))
        .collect();
    let (root, mut a) = write_mode_on("doc-text-fence-words", &format!("# A\n\n{paragraphs}"), 2);
    write_screen_is_whole(&mut a, "before the fence");
    typ(&mut a, "```");
    write_screen_is_whole(&mut a, "after the fence");
    let _ = fs::remove_dir_all(&root);
}

// DOC-25 (D18-1, D16-8): a jump to the end of a note after a fence opened at the top renders the
// rows of the screen before the draw: they are code, as in the whole.
#[tokio::test]
async fn a_jump_after_a_fence_at_the_top_shows_the_rows_of_the_whole() {
    let paragraphs: String = (0..2000)
        .map(|i| format!("paragraph {i} has five words\n\n"))
        .collect();
    let (root, mut a) = write_mode_on("doc-text-fence-jump", &format!("# A\n\n{paragraphs}"), 2);
    typ(&mut a, "```");
    draw(&mut a, 80, 50);
    let last = a.docs.writer().editor().lines.len() - 1;
    a.editor(EditorMsg::Cursor { row: last, col: 0 });
    write_screen_is_whole(&mut a, "after the jump");
    let _ = fs::remove_dir_all(&root);
}

// DOC-8, DOC-10, BUDGET-1 (D20-1): `esc` after an edit of a rust file of 10,000 lines, also after a
// key that changes the state of the highlight of the lines after it, renders at most the screen
// and the margin, and no render of the whole file.
#[tokio::test]
async fn esc_after_an_edit_of_a_long_code_file_renders_the_window() {
    const CODE: &str = "src/x.rs";
    let code: String = (0..2500)
        .map(|i| format!("fn f{i}() -> u8 {{\n    let s = \"a\"; // a note\n    1\n}}\n"))
        .collect();
    let root = repo("doc-text-code-esc", &[(CODE, &code)]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 50,
    });
    a.open_file(root.join(CODE));
    until(&mut a, "the blocks of the document", |a| {
        a.docs
            .writer()
            .document()
            .is_some_and(|d| d.kept().block_count() > 1)
    })
    .await;
    a.focus_on(Focus::Note);
    draw(&mut a, 80, 50);
    for typed in ["x", "{"] {
        key(&mut a, KeyCode::Char('i'));
        a.editor(EditorMsg::Cursor { row: 2, col: 0 });
        typ(&mut a, typed);
        draw(&mut a, 80, 50);
        let renders = a.docs.writer().renders();
        key(&mut a, KeyCode::Esc);
        let screen = draw(&mut a, 80, 50);
        assert!(
            screen.iter().any(|row| row.contains("fn f0()")),
            "read mode shows the file: {screen:#?}"
        );
        let renders = a.docs.writer().renders() - renders;
        assert!(
            renders <= 100,
            "after {typed}: the lines of the screen and the margin: {renders}"
        );
    }
    let _ = fs::remove_dir_all(&root);
}

// DOC-10, DOC-25, BUDGET-1 (D19-2): read mode of a note of 10,000 lines renders the screen and
// the margin: `esc` after an edit, and a resize, render no block of the rest; a jump to the end
// renders the blocks that it reaches, and the screen there is the one of the whole.
#[tokio::test]
async fn read_mode_renders_the_window_after_esc_and_a_resize() {
    let (root, mut a) = long_note_in_write_mode("doc-text-read-limit");
    typ(&mut a, "x");
    draw(&mut a, 80, 50);
    let renders = a.docs.writer().renders();
    key(&mut a, KeyCode::Esc);
    draw(&mut a, 80, 50);
    let made = a.docs.writer().renders() - renders;
    assert!(made <= 60, "esc renders the screen and the margin: {made}");
    let renders = a.docs.writer().renders();
    a.send(Msg::Resize {
        width: 60,
        height: 50,
    });
    draw(&mut a, 60, 50);
    let made = a.docs.writer().renders() - renders;
    assert!(
        made <= 60,
        "a resize renders the screen and the margin: {made}"
    );
    key(&mut a, KeyCode::Char('G'));
    let screen = draw(&mut a, 60, 50);
    assert!(
        screen.iter().any(|row| row.contains("paragraph 4999")),
        "the end of the note shows: {screen:#?}"
    );
    read_view_is(&a, &kept(&a).text.to_vec(), "the window at the end");
    let _ = fs::remove_dir_all(&root);
}

/// The counts of the work of a key: the lines that the models compared or copied, the lines and
/// the bytes that the hashes read, and the scans of the tags.
fn work() -> [usize; 4] {
    [
        markdown::lines_read(),
        ui::lines_hashed(),
        ui::bytes_hashed(),
        ui::made("tags"),
    ]
}

/// Write mode on the file `file` of `text` in the middle of a screen of 50 rows, after a typed key:
/// the first key of write mode compares the text with the one of read mode.
fn write_mode_in(name: &str, file: &str, text: &str) -> (PathBuf, Driver) {
    let root = repo(name, &[(A, "# A\n\nthe first note\n"), (file, text)]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 120,
        height: 50,
    });
    a.open_file(root.join(A));
    a.tick();
    a.open_file(root.join(file));
    a.tick();
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::Char('i'));
    for _ in 0..20 {
        key(&mut a, KeyCode::Down);
    }
    typ(&mut a, "x");
    draw(&mut a, 120, 50);
    (root, a)
}

// DOC-7, BUDGET-1 (D15-3, D17-5): a typed key in write mode of a long note, and of a long code file,
// with its draw, reads only the line that it changed and the window: the model compares and copies
// no other line, the tags of the head come from its blocks with no scan of the whole text, and no
// hash reads the text. A typed tag shows in the head.
#[tokio::test]
async fn a_key_reads_only_its_lines_and_the_window() {
    let note: String = (0..5000)
        .map(|i| format!("paragraph {i} of the note #tag{}\n\n", i % 3))
        .collect();
    let code: String = (0..3000)
        .map(|i| format!("fn f{i}() {{\n    let s = {i}; // the line #{i}\n}}\n"))
        .collect();
    let cases = [
        (
            "doc-text-key-lines-note",
            "docs/notes/2026-11-21-b.md",
            format!("# B\n\n{note}"),
        ),
        ("doc-text-key-lines-code", "src/x.rs", code),
    ];
    for (name, file, text) in cases {
        let (root, mut a) = write_mode_in(name, file, &text);
        let before = work();
        typ(&mut a, "y");
        let screen = draw(&mut a, 120, 50);
        let [lines, hashed, bytes, tags] = array::from_fn(|i| work()[i] - before[i]);
        assert!(
            lines <= 2,
            "{file}: the model compares and copies the changed line only: {lines}"
        );
        assert_eq!(hashed, 0, "{file}: no hash of the lines of the editor");
        assert!(
            bytes < text.len() / 8,
            "{file}: the hashes read the window, not the text: {bytes}"
        );
        assert_eq!(tags, 0, "{file}: no scan of the tags of the whole text");
        let row = a.docs.writer().editor().row;
        assert!(
            a.docs.writer().editor().lines[row].contains("xy"),
            "{file}: the typed chars"
        );
        assert!(
            screen.iter().any(|r| r.contains("xy")),
            "{file}: {screen:#?}"
        );
        if file.ends_with(".md") {
            assert!(
                screen.iter().any(|r| r.contains("#tag0 #tag1 #tag2")),
                "the tags in the head: {screen:#?}"
            );
            typ(&mut a, " #fresh");
            let screen = draw(&mut a, 120, 50);
            assert!(
                screen.iter().any(|r| r.contains("#fresh")),
                "a typed tag shows in the head: {screen:#?}"
            );
        }
        let _ = fs::remove_dir_all(&root);
    }
}

/// A note of 10,000 lines of short paragraphs.
fn ten_thousand_lines() -> String {
    let paragraphs: String = (0..5000)
        .map(|i| format!("paragraph {i} has five words\n\n"))
        .collect();
    format!("# B\n\n{paragraphs}")
}

/// The blocks of the body `body` of the open note of `a`, all rendered at the width of its read
/// view.
fn whole_read(a: &Driver, body: &str) -> markdown::Kept {
    let area = ui::layout(a, editor::Pass::Front)
        .note_area()
        .expect("the note pane");
    let width = usize::from(ui::read_area(a, area).1.width);
    let mut whole = markdown::Kept::new(true);
    whole.update(&markdown::plain(body), width, None);
    whole
}

/// The rows of the body of the read view of `a` on the screen of 50 rows are the rows of `whole`
/// from the row of the first line of the screen, and the words of the note are the ones of `whole`
/// (DOC-9, DOC-25). The rows above the screen that are not rendered count as their source lines.
fn screen_is_whole(a: &mut Driver, whole: &markdown::Kept, when: &str) {
    draw(a, 80, 50);
    let d = a.docs.writer().document().expect("the model");
    let (scroll, head) = (a.docs.writer().view().scroll(), d.head_rows());
    let body = scroll.saturating_sub(head)..(scroll + 40).saturating_sub(head);
    assert!(
        d.kept().current_in(body.clone()),
        "{when}: the rows of the screen are rendered: {body:?}"
    );
    let first = d
        .kept()
        .view(d.kept().blocks_in(body.clone()).start)
        .expect("the first block of the screen");
    let from = whole
        .view(
            whole
                .block_of_line(first.line)
                .expect("the block of a new parse"),
        )
        .expect("a view")
        .row;
    let rows = kept(a).text.to_vec();
    let text = whole.text();
    let at = |row: usize| row + from - first.row;
    let end = body
        .end
        .min(rows.len() - head)
        .min(text.len() + first.row - from);
    assert_eq!(
        rows[head + body.start..head + end],
        text[at(body.start)..at(end)],
        "{when}: the rows of the screen are the rows of the whole"
    );
    assert_eq!(
        d.kept().totals().1,
        whole.totals().1,
        "{when}: the words of the whole"
    );
    read_view_is(a, &rows, when);
}

// DOC-9, DOC-17: the open of a note of 10,000 lines renders in the runtime only the blocks of the
// first screen and the margin; the first draw renders nothing more and shows the rows of the
// whole render, and the word count is the one of the whole.
#[tokio::test]
async fn an_open_renders_only_the_visible_part() {
    let body = ten_thousand_lines();
    let root = repo(
        "doc-text-open-visible",
        &[(A, "# A\n\nthe first note\n"), (B, &body)],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 50,
    });
    a.open_file(root.join(A));
    a.tick();
    a.alone(|app, cmds| files::open_file(app, cmds, root.join(B)));
    let open = a.waiting().iter().find_map(|c| match c {
        core_app::Cmd::Docs(docs::Cmd::Library(library::Cmd::OpenDocument {
            ticket,
            path,
            text,
            wrap,
            visible,
        })) => Some(core_app::Cmd::docs(library::Cmd::OpenDocument {
            ticket: *ticket,
            path: path.clone(),
            text: text.clone(),
            wrap: *wrap,
            visible: *visible,
        })),
        _ => None,
    });
    let answer = perform::perform(
        open.expect("the open"),
        &perform::Context::new(root.clone()),
    );
    let made = answer.iter().find_map(|m| {
        if let Msg::Docs(docs::News::Library(library::News::Opened { kept: Some(k), .. })) = m {
            Some(k.renders())
        } else {
            None
        }
    });
    assert!(
        made.is_some_and(|n| n <= 40),
        "the runtime renders the blocks of the screen and the margin: {made:?}"
    );
    a.tick();
    assert_eq!(
        a.docs.library_view().current,
        Some(&root.join(B)),
        "the answer opens B"
    );
    let whole = whole_read(&a, &body);
    screen_is_whole(&mut a, &whole, "the first draw");
    assert!(
        a.docs.writer().renders() <= 40,
        "the loop renders no block: {}",
        a.docs.writer().renders()
    );
    let _ = fs::remove_dir_all(&root);
}

// DOC-9, DOC-17: the open at a line far down of a note of 10,000 lines renders the blocks of the
// screen there and no others; the screen shows the rows of the whole render there.
#[tokio::test]
async fn an_open_at_a_line_renders_only_the_screen_there() {
    let body = ten_thousand_lines();
    let root = repo(
        "doc-text-open-at-line",
        &[(A, "# A\n\nthe first note\n"), (B, &body)],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 50,
    });
    a.open_file(root.join(A));
    a.tick();
    open_step(&mut a, B, Some(8001));
    a.tick();
    assert_eq!(a.docs.library_view().current, Some(&root.join(B)));
    let screen = draw(&mut a, 80, 50).join("\n");
    assert!(
        screen.contains("paragraph 3999 has"),
        "the screen at the line: {screen}"
    );
    assert!(
        a.docs.writer().renders() <= 80,
        "the blocks of the screen there: {}",
        a.docs.writer().renders()
    );
    let whole = whole_read(&a, &body);
    screen_is_whole(&mut a, &whole, "the open at a line");
    let _ = fs::remove_dir_all(&root);
}

// DOC-25, BUDGET-1 (D16-8): `G` after the open of a note of 10,000 lines renders the blocks of the
// last screen only: the blocks between are skimmed, and the screen shows the rows of the whole.
#[tokio::test]
async fn a_jump_to_the_end_after_an_open_renders_only_the_last_screen() {
    let body = ten_thousand_lines();
    let root = repo("doc-text-open-jump", &[(B, &body)]);
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 50,
    });
    a.open_file(root.join(B));
    a.tick();
    a.focus_on(Focus::Note);
    draw(&mut a, 80, 50);
    let before = a.docs.writer().renders();
    key(&mut a, KeyCode::Char('G'));
    let screen = draw(&mut a, 80, 50).join("\n");
    assert!(
        screen.contains("paragraph 4999 has"),
        "the end of the note: {screen}"
    );
    let made = a.docs.writer().renders() - before;
    assert!(
        made <= 60,
        "the blocks of the last screen and the margin: {made}"
    );
    let whole = whole_read(&a, &body);
    screen_is_whole(&mut a, &whole, "after G");
    let _ = fs::remove_dir_all(&root);
}

// DOC-10, BUDGET-1 (D16-8): after a fence typed at the top of a note of 10,000 lines, a jump to a
// line far down and an edit there render the blocks of the screen there only, and the screen has
// the rows of the whole.
#[tokio::test]
async fn an_edit_far_below_a_fence_renders_only_its_window() {
    let (root, mut a) = long_note_in_write_mode("doc-text-edit-far-below");
    typ(&mut a, "```");
    draw(&mut a, 80, 50);
    let before = a.docs.writer().renders();
    a.editor(EditorMsg::Cursor { row: 8000, col: 0 });
    draw(&mut a, 80, 50);
    typ(&mut a, "y");
    let made = a.docs.writer().renders() - before;
    assert!(
        made <= 70,
        "the blocks of the screen there and the margin: {made}"
    );
    write_screen_is_whole(&mut a, "after the edit far below");
    let _ = fs::remove_dir_all(&root);
}

// DOC-7, DOC-10, VIEW-7 (D24-2, D24-3): before the fit of a move of the cursor, the view takes no
// live block of another cursor line: it shows a placeholder, with no row of the text; the fit gives
// the rows of the new cursor line. A line of only tags shows its source while the cursor is on it,
// and nothing else.
#[tokio::test]
async fn the_view_takes_no_live_block_of_another_cursor_line() {
    let body = format!(
        "# A\n\n#one\n\n#two\n\n{}",
        (0..2_000)
            .map(|i| format!("paragraph {i}\n\n"))
            .collect::<String>()
    );
    let (root, mut a) = write_mode_on("doc-text-other-live", &body, 2);
    let area = ui::layout(&a, editor::Pass::Front)
        .editor_area()
        .expect("write mode shows");
    let body_rows = |a: &Driver| {
        let plan = ui::write_plan(a, editor::Pass::Front, area);
        let head = plan.shown.head.len();
        (head..head + 12)
            .map(|i| {
                plan.shown
                    .row(i)
                    .spans
                    .iter()
                    .map(|s| s.content.to_string())
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
    };
    let shows = |rows: &[String], tag: &str| rows.iter().any(|r| r.trim() == tag);
    let rows = body_rows(&a);
    assert!(
        shows(&rows, "#one") && !shows(&rows, "#two"),
        "the cursor line shows its source: {rows:#?}"
    );
    let _ = a.alone(|app, _| {
        docs::Docs::update(
            &mut app.docs,
            docs::Msg::Editor(EditorMsg::Cursor { row: 4, col: 0 }),
            app.now,
        )
    });
    let rows = body_rows(&a);
    assert!(
        rows.iter().all(|r| r.trim().is_empty()),
        "before the fit, a placeholder: no row of the text: {rows:#?}"
    );
    draw(&mut a, 80, 50);
    let rows = body_rows(&a);
    assert!(
        shows(&rows, "#two") && !shows(&rows, "#one"),
        "after the fit, the new cursor line shows its source, the old one nothing: {rows:#?}"
    );
    let _ = fs::remove_dir_all(&root);
}

// VIEW-4, VIEW-6, BUDGET-1 (D24-1, S81-121): the model lays the recap in the head of a note once
// for its text and the width; keys in read mode and in write mode, with their draws, only color
// its rows.
#[tokio::test]
async fn the_recap_is_laid_once_for_its_text_and_width() {
    let root = repo(
        "doc-text-recap-once",
        &[(A, "# A\n\nfirst paragraph\n\nsecond paragraph\n")],
    );
    let text: String = (0..40)
        .map(|i| format!("- Decides {i}: the **hall** and `code` with a [link](http://x.y).\n"))
        .collect();
    let recap = Recap {
        text,
        of_hash: String::new(),
        of_text: String::new(),
        at: chrono::Local::now(),
        auto: true,
    };
    saved(&root, |s| s.file(A).recap = Some(recap));
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 50,
    });
    a.open_file(root.join(A));
    a.tick();
    a.focus_on(Focus::Note);
    let screen = draw(&mut a, 80, 50).join("\n");
    assert!(
        screen.contains("RECAP") && screen.contains("Decides 0"),
        "the recap shows: {screen}"
    );
    let laid = a.docs.work().recaps_laid();
    for code in [
        KeyCode::Down,
        KeyCode::Down,
        KeyCode::Char('i'),
        KeyCode::Down,
        KeyCode::Char('x'),
    ] {
        key(&mut a, code);
        draw(&mut a, 80, 50);
    }
    assert_eq!(
        a.docs.work().recaps_laid(),
        laid,
        "no key lays the recap again"
    );
    a.send(Msg::Resize {
        width: 50,
        height: 50,
    });
    draw(&mut a, 50, 50);
    assert!(
        a.docs.work().recaps_laid() > laid,
        "a new width lays it again"
    );
    let _ = fs::remove_dir_all(&root);
}

// VIEW-4, VIEW-7, BUDGET-1 (D24-2, D24-5): before the fit of a jump of the cursor far down, the view
// of write mode renders no block and builds no text of the whole note: it shows a placeholder,
// the head over an empty text; the fit renders the blocks around the cursor line.
#[tokio::test]
async fn before_the_fit_the_view_renders_no_block() {
    let words = "words that wrap ".repeat(14);
    let body = format!(
        "# A\n\n{}",
        (0..1_000)
            .map(|i| format!("paragraph {i} {words}\n\n"))
            .collect::<String>()
    );
    let (root, mut a) = write_mode_on("doc-text-around", &body, 2);
    let area = ui::layout(&a, editor::Pass::Front)
        .editor_area()
        .expect("write mode shows");
    let _ = a.alone(|app, _| {
        docs::Docs::update(
            &mut app.docs,
            docs::Msg::Editor(EditorMsg::Cursor { row: 1_000, col: 0 }),
            app.now,
        )
    });
    let renders = a.docs.writer().renders();
    let plan = ui::write_plan(&a, editor::Pass::Front, area);
    assert_eq!(
        a.docs.writer().renders(),
        renders,
        "the view renders no block"
    );
    assert_eq!(
        plan.shown.total,
        plan.shown.head.len(),
        "a placeholder: the head over an empty text"
    );
    let screen = draw(&mut a, 80, 50);
    assert!(
        screen.iter().any(|r| r.contains("paragraph 499")),
        "the fit shows the rows of the cursor line: {screen:#?}"
    );
    let _ = fs::remove_dir_all(&root);
}

// BUDGET-1 (6.4.5): the key of the rows of read mode of a held text that an edit changed, with no
// hash of its lines, comes from its editor: it hashes no line of the editor.
#[tokio::test]
async fn the_read_key_of_an_edited_text_hashes_no_line() {
    let note: String = (0..5000)
        .map(|i| format!("paragraph {i} of the note\n\n"))
        .collect();
    let (root, mut a) = write_mode_in(
        "doc-text-read-key-no-hash",
        "docs/notes/2026-11-21-b.md",
        &format!("# B\n\n{note}"),
    );
    typ(&mut a, "y");
    let before = ui::lines_hashed();
    let open = info::note(&a).expect("the note is open");
    let (key, _) = ui::read_key(&a, editor::Pass::Front, open, 80);
    assert_eq!(
        ui::lines_hashed(),
        before,
        "the key hashes no line of the editor"
    );
    typ(&mut a, "z");
    let open = info::note(&a).expect("the note is open");
    assert_ne!(
        ui::read_key(&a, editor::Pass::Front, open, 80).0,
        key,
        "a new version has a new key"
    );
    let _ = fs::remove_dir_all(&root);
}

// DOC-2, VIEW-6 (D27-5): two apps on one thread share the cache of the view: with the same note at
// the same version of their editors and other texts, the keys of read mode differ, since the
// identity of the app is in the key of a text with no hash of its lines.
#[tokio::test]
async fn two_apps_with_one_version_of_other_texts_have_other_read_keys() {
    let root = repo("doc-text-read-key-apps", &[(A, "# A\n\nthe first note\n")]);
    let started = |typed: &str| {
        let mut a = app(&root);
        a.send(Msg::Resize {
            width: 120,
            height: 50,
        });
        a.open_file(root.join(A));
        a.tick();
        a.focus_on(Focus::Note);
        key(&mut a, KeyCode::Char('i'));
        typ(&mut a, typed);
        a
    };
    let (a, b) = (started("y"), started("z"));
    let (ea, eb) = (a.docs.writer().editor(), b.docs.writer().editor());
    assert_eq!(ea.version(), eb.version(), "the same version");
    assert_ne!(ea.text(), eb.text(), "other texts");
    let key = |a: &Driver| {
        ui::read_key(
            a,
            editor::Pass::Front,
            info::note(a).expect("the note is open"),
            80,
        )
        .0
    };
    assert_ne!(key(&a), key(&b), "other keys");
    let _ = fs::remove_dir_all(&root);
}

// MODEL-7: a draw of a large markdown file in read mode makes no block of the model; the unit
// test `the_view_calls_no_renderer` counts the calls of the renderer itself (VIEW-4).
#[tokio::test]
async fn a_draw_in_read_mode_makes_no_block() {
    let paragraphs: String = (0..5000).map(|i| format!("paragraph {i}\n\n")).collect();
    let root = repo(
        "doc-text-view-calls-no-renderer",
        &[(A, &format!("# A\n\n{paragraphs}"))],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 50,
    });
    a.open_file(root.join(A));
    let made = blocks_made(&a);
    let screen = view_alone(&a, 80, 50);
    assert_eq!(blocks_made(&a), made, "the draw renders no block");
    assert!(
        screen.iter().any(|row| row.contains("paragraph")),
        "the note shows: {screen:#?}"
    );
    let _ = fs::remove_dir_all(&root);
}

/// The rows of the head of the read view: the title, the date and tags, the recap.
fn head_rows(a: &Driver) -> Vec<String> {
    let g = kept(a);
    g.text.range(0..g.head).cloned().collect()
}

// BUDGET-1, DOC-2, DOC-25 (A6R-1): at the end of a long note, the recap hidden and shown again and
// a resize are a new head or a new width of the same text: the model compares and copies no line,
// renders only the blocks of the window, and the window has the rows of the model.
#[tokio::test]
async fn a_new_head_or_width_at_the_end_reads_no_line() {
    let (root, mut a) = long_note_with_recap("doc-text-end-rekey", true);
    key(&mut a, KeyCode::End);
    draw(&mut a, 80, 50);
    assert!(
        head_rows(&a).iter().any(|r| r.contains("RECAP")),
        "the head has the recap"
    );
    for (keys, width, recap) in [("R", 80, false), ("R", 80, true), ("", 60, true)] {
        let (before, made) = (work(), blocks_made(&a));
        typ(&mut a, keys);
        a.send(Msg::Resize { width, height: 50 });
        let screen = draw(&mut a, width, 50);
        let lines = work()[0] - before[0];
        assert_eq!(lines, 0, "{keys:?} at {width}: no line compared or copied");
        let made = blocks_made(&a) - made;
        assert!(
            made <= 80,
            "{keys:?} at {width}: the blocks of the window: {made}"
        );
        assert_eq!(
            head_rows(&a).iter().any(|r| r.contains("RECAP")),
            recap,
            "{keys:?}: the recap in the head"
        );
        assert!(
            screen.iter().any(|row| row.contains("paragraph 4999")),
            "the end of the note shows: {screen:#?}"
        );
        read_view_is(&a, &kept(&a).text.to_vec(), "the window at the end");
    }
    let _ = fs::remove_dir_all(&root);
}

// BUDGET-1, DOC-1, DOC-7 (A6R-6): at the end of a long note, a typed key and Esc back to read mode
// compare and copy only the lines that changed: read mode reads the text that the note pane holds
// from its editor, which names the lines that changed, and keeps the rows of before write mode
// where the blocks stay.
#[tokio::test]
async fn the_way_back_from_write_mode_at_the_end_reads_its_lines_only() {
    let paragraphs: Vec<String> = (0..5000).map(|i| format!("paragraph {i}")).collect();
    let root = repo(
        "doc-text-end-esc",
        &[(A, &format!("# A\n\n{}", paragraphs.join("\n\n")))],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 50,
    });
    a.open_file(root.join(A));
    a.tick();
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::End);
    draw(&mut a, 80, 50);
    key(&mut a, KeyCode::Char('i'));
    draw(&mut a, 80, 50);
    key(&mut a, KeyCode::End);
    typ(&mut a, "x");
    draw(&mut a, 80, 50);
    let (before, made) = (work(), blocks_made(&a));
    key(&mut a, KeyCode::Esc);
    let screen = draw(&mut a, 80, 50);
    let lines = work()[0] - before[0];
    assert!(
        lines <= 4,
        "Esc compares and copies the lines that changed: {lines}"
    );
    let made = blocks_made(&a) - made;
    assert!(made <= 80, "Esc renders the blocks of the window: {made}");
    assert!(
        screen.iter().any(|row| row.contains("paragraph 4999x")),
        "the typed char at the end: {screen:#?}"
    );
    read_view_is(&a, &kept(&a).text.to_vec(), "the window at the end");
    let _ = fs::remove_dir_all(&root);
}

/// The lines that `key` makes the models compare, copy and hash at the end of a note of `n`
/// paragraphs in write mode: `i`, a typed char, and Esc, twice; the second `i` comes after a save.
fn write_mode_work_at_the_end(n: usize) -> Vec<(&'static str, usize, usize)> {
    let paragraphs: Vec<String> = (0..n).map(|i| format!("paragraph {i}")).collect();
    let root = repo(
        &format!("doc-text-i-esc-{n}"),
        &[(A, &format!("# A\n\n{}", paragraphs.join("\n\n")))],
    );
    let mut a = app(&root);
    a.send(Msg::Resize {
        width: 80,
        height: 50,
    });
    a.open_file(root.join(A));
    a.tick();
    a.focus_on(Focus::Note);
    key(&mut a, KeyCode::End);
    draw(&mut a, 80, 50);
    let mut work_of = Vec::new();
    for _ in 0..2 {
        for (name, code) in [
            ("i", KeyCode::Char('i')),
            ("End", KeyCode::End),
            ("x", KeyCode::Char('x')),
            ("Esc", KeyCode::Esc),
        ] {
            let before = work();
            key(&mut a, code);
            let screen = draw(&mut a, 80, 50);
            let after = work();
            work_of.push((name, after[0] - before[0], after[1] - before[1]));
            assert!(
                screen
                    .iter()
                    .any(|row| row.contains(&format!("paragraph {}", n - 1))),
                "{name}: the end of the note shows: {screen:#?}"
            );
        }
    }
    let _ = fs::remove_dir_all(&root);
    work_of
}

// BUDGET-1, DOC-1, DOC-7 (A6R-11): at the end of a long note, `i`, a typed char and Esc compare,
// copy and hash only the lines that changed, also the second time, after a save: write mode starts
// on the editor that holds the text, and Esc hashes no line for the key of read mode. The work is
// the same at two lengths of the note.
#[tokio::test]
async fn write_mode_and_back_at_the_end_read_and_hash_only_the_changed_lines() {
    for n in [2000, 4000] {
        for (name, read, hashed) in write_mode_work_at_the_end(n) {
            assert!(
                read <= 4,
                "{name} at {n} paragraphs: the lines compared or copied: {read}"
            );
            assert_eq!(hashed, 0, "{name} at {n} paragraphs: the lines hashed");
        }
    }
}
