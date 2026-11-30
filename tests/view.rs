//! The screen is a function of the model (chapter 5 of the zendo book): the view reads the model,
//! changes nothing, and builds the whole frame each time.

mod common;

use common::*;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::crossterm::event::KeyCode;
use zendo::app::{Focus, Msg};

const A: &str = "docs/notes/2026-11-20-a.md";

/// A model with a document that is longer than the screen, the tree and the chat open, and the
/// cursor of the reader below the first screen.
fn long_document(name: &str) -> (std::path::PathBuf, zendo::runtime::Driver) {
    let body: String = (0..150).map(|n| format!("line {n} of the document\n\n")).collect();
    let root = repo(name, &[(A, &format!("# A\n\n{body}"))]);
    let mut a = app(&root);
    a.send(Msg::Resize { width: 140, height: 30 });
    a.toggle_tree();
    a.open_panel();
    a.focus = Focus::Note;
    (0..40).for_each(|_| key(&mut a, KeyCode::Down));
    (root, a)
}

/// One frame of the view of `app` on `terminal`.
fn frame(terminal: &mut Terminal<TestBackend>, app: &zendo::app::App) -> Vec<String> {
    terminal.draw(|f| drop(zendo::ui::draw(f, app, Default::default()))).unwrap();
    let buffer = terminal.backend().buffer();
    let width = usize::from(buffer.area.width);
    buffer.content().chunks(width).map(|row| row.iter().map(|cell| cell.symbol()).collect()).collect()
}

/// What the keys and the mouse changed in the model, and a draw must not change.
fn places(app: &zendo::app::App) -> (usize, usize, usize, usize, usize, Focus) {
    (app.reader.scroll(), app.reader.row(), app.reader.col(), app.files.tree().sel, app.files.tree().scroll, app.focus)
}

// VIEW-1: the view takes the model by shared reference, so the compiler checks that it changes
// no cursor, no scroll and no flag. Two draws leave each place of the model as it was, and the
// model asks for no command after them.
#[tokio::test]
async fn the_view_does_not_change_the_model() {
    let (root, mut a) = long_document("view-pure");
    let before = places(&a);
    assert!(before.0 > 0, "the reader is scrolled: {before:?}");
    let mut terminal = Terminal::new(TestBackend::new(140, 30)).unwrap();
    let first = frame(&mut terminal, &a);
    let second = frame(&mut terminal, &a);
    assert_eq!(places(&a), before, "the draws changed no place");
    assert_eq!(first, second);
    assert!(a.core().take_out().is_empty(), "the draws asked for no command");
    let _ = std::fs::remove_dir_all(&root);
}

// VIEW-2, VIEW-3: the view builds the whole frame from the model: a terminal that showed a
// different screen and a new terminal show the same lines after one draw.
#[tokio::test]
async fn the_same_model_gives_the_same_screen() {
    let (root, a) = long_document("view-same");
    let mut new = Terminal::new(TestBackend::new(140, 30)).unwrap();
    let mut used = Terminal::new(TestBackend::new(140, 30)).unwrap();
    used.draw(|f| {
        let area = f.area();
        f.buffer_mut().set_style(area, ratatui::style::Style::new().bg(ratatui::style::Color::Red));
        area.positions().for_each(|at| drop(f.buffer_mut()[at].set_symbol("X")));
    })
    .unwrap();
    let (on_new, on_used) = (frame(&mut new, &a), frame(&mut used, &a));
    assert!(on_new.iter().any(|row| row.contains("line ")), "the document shows: {on_new:#?}");
    assert_eq!(on_new, on_used, "no cell of the screen before shows through");
    assert_eq!(new.backend().buffer(), used.backend().buffer(), "the styles are the same too");
    let _ = std::fs::remove_dir_all(&root);
}
