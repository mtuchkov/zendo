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
    a.focus_on(Focus::Note);
    (0..40).for_each(|_| key(&mut a, KeyCode::Down));
    (root, a)
}

/// One frame of the view of `app` on `terminal`.
fn frame(terminal: &mut Terminal<TestBackend>, app: &zendo::app::App) -> Vec<String> {
    terminal.draw(|f| drop(zendo::ui::draw(f, app, app.now))).unwrap();
    let buffer = terminal.backend().buffer();
    let width = usize::from(buffer.area.width);
    buffer.content().chunks(width).map(|row| row.iter().map(|cell| cell.symbol()).collect()).collect()
}

/// What the keys and the mouse changed in the model, and a draw must not change.
fn places(app: &zendo::app::App) -> (usize, usize, usize, usize, usize, Focus) {
    (app.docs.writer.view().scroll(), app.docs.writer.view().row(), app.docs.writer.view().col(), app.docs.files.tree().sel, app.docs.files.tree().scroll, app.focus)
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
    assert!(zendo::app::step::finish(a.core(), Default::default()).is_empty(), "the draws asked for no command");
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
        for at in area.positions() {
            f.buffer_mut()[at].set_symbol("X");
        }
    })
    .unwrap();
    let (on_new, on_used) = (frame(&mut new, &a), frame(&mut used, &a));
    assert!(on_new.iter().any(|row| row.contains("line ")), "the document shows: {on_new:#?}");
    assert_eq!(on_new, on_used, "no cell of the screen before shows through");
    assert_eq!(new.backend().buffer(), used.backend().buffer(), "the styles are the same too");
    let _ = std::fs::remove_dir_all(&root);
}

/// One frame of `app` at the time `at`: its cells, and the elements that it names for the mouse.
fn frame_at(app: &mut zendo::app::App, at: std::time::Instant) -> (ratatui::buffer::Buffer, Vec<(ratatui::layout::Rect, zendo::app::Target)>) {
    let mut terminal = Terminal::new(TestBackend::new(140, 30)).unwrap();
    let mut hits = Vec::new();
    terminal.draw(|f| hits = zendo::app::fit::draw(app, f, zendo::runtime::clock::at(at))).unwrap();
    (terminal.backend().buffer().clone(), hits)
}

// VIEW-5, VIEW-8: the button of a session that started to blink at T0 changes only its style
// with the time. The frames at T0, at T0 + 100 ms and at T0 + 500 ms have the same symbols in
// the same cells and the same elements for the mouse; only the style differs.
#[tokio::test]
async fn an_animation_changes_only_the_style() {
    use std::time::{Duration, Instant};
    let (root, mut a) = long_document("view-blink");
    let start = Instant::now();
    a.arrange(|app| app.attention.blink_since(1, start));
    let frames: Vec<_> = [0, 100, 500].map(|ms| frame_at(a.core(), start + Duration::from_millis(ms))).into();
    let symbols = |buffer: &ratatui::buffer::Buffer| buffer.content().iter().map(|cell| cell.symbol().to_string()).collect::<Vec<_>>();
    assert!(symbols(&frames[0].0).concat().contains("F7"), "the button of the blinking session shows");
    for (buffer, hits) in &frames[1..] {
        assert_eq!(symbols(buffer), symbols(&frames[0].0), "each symbol stays in its cell");
        assert_eq!(hits, &frames[0].1, "the elements for the mouse are the same");
    }
    assert!(frames[0].0 != frames[1].0 && frames[1].0 != frames[2].0 && frames[0].0 != frames[2].0, "the style follows the time");
    let _ = std::fs::remove_dir_all(&root);
}

// VIEW-1, MSG-3: the draw of the runtime takes the time of the frame and writes nothing into the
// model: the time of the model is the time of its last message.
#[tokio::test]
async fn the_draw_does_not_change_the_time_of_the_model() {
    use std::time::Duration;
    let (root, mut a) = long_document("view-time");
    let before = a.now;
    let later = zendo::runtime::clock::at(before.instant + Duration::from_secs(90_000));
    let mut terminal = Terminal::new(TestBackend::new(140, 30)).unwrap();
    terminal.draw(|f| drop(zendo::app::fit::draw(a.core(), f, later))).unwrap();
    assert_eq!(a.now, before, "the draw left the time of the model as it was");
    let _ = std::fs::remove_dir_all(&root);
}
