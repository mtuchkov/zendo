//! The geometry of the screen is a pure function of the model: `update` and the view take it
//! from the same function (chapter 6 of the zendo book).

mod common;

use common::*;
use zendo::app::{Focus, Mode, Msg};
use ratatui::crossterm::event::KeyCode;
use zendo::ui::{Base, Body, layout, read_plan};

const A: &str = "docs/notes/2026-11-20-a.md";

/// The panes of the layout of `app`, left to right.
fn panes(app: &zendo::app::App) -> Vec<(Focus, ratatui::layout::Rect)> {
    match layout(app).base {
        Base::Rows(rows) => match rows.body {
            Body::Panes(panes) => panes,
            other => panic!("not the panes: {other:?}"),
        },
        other => panic!("not the rows: {other:?}"),
    }
}

// LAYOUT-1, LAYOUT-2, LAYOUT-6: three open panes and the help over them, on a small and on a
// large screen: `layout` gives the same result each time, the view draws each pane in the
// rectangle of `layout`, and the overlay does not move the panes under it.
#[tokio::test]
async fn update_and_view_have_the_same_sizes() {
    let root = repo("layout-sizes", &[(A, "# A\n\nfirst line\n")]);
    let mut a = app(&root);
    a.toggle_tree();
    a.open_panel();
    a.state.layout = "wide".into();
    for (width, height) in [(80, 24), (200, 50)] {
        a.send(Msg::Resize { width, height });
        let first = layout(a.core());
        assert_eq!(first, layout(a.core()), "the same model gives the same layout");
        assert_eq!((first.area.width, first.area.height), (width, height));
        let shown = panes(a.core());
        let screen = draw(&mut a, width, height);
        assert_eq!(shown, panes(a.core()), "the draw changes no size");
        // Each pane after the first starts with the edge that the view draws at its left side.
        for (pane, rect) in shown.iter().skip(1) {
            let edge = screen[usize::from(rect.y)].chars().nth(usize::from(rect.x));
            assert_eq!(edge, Some('│'), "{pane:?} is drawn at {rect:?} ({width} by {height})");
        }
        // The panes stand side by side on the screen, with no gap and no overlap.
        assert!(shown.windows(2).all(|pair| pair[0].1.right() == pair[1].1.x), "{shown:?}");
        assert!(shown.last().is_some_and(|(_, rect)| rect.right() <= width), "{shown:?}");
        a.mode = Mode::Help;
        a.send(Msg::Tick);
        assert_eq!(shown, panes(a.core()), "the help does not move the panes under it");
        a.mode = Mode::Read;
        a.send(Msg::Tick);
    }
    let _ = std::fs::remove_dir_all(&root);
}

// LAYOUT-3: a document that is longer than its pane, and keys that move the cursor down, with
// no draw between them: after each `update` the scroll of the model shows the row of the cursor
// inside the height that `layout` gives.
#[tokio::test]
async fn the_cursor_is_visible_after_update() {
    let body: String = (0..120).map(|n| format!("line {n}\n\n")).collect();
    let root = repo("layout-cursor", &[(A, &format!("# A\n\n{body}"))]);
    let mut a = app(&root);
    a.send(Msg::Resize { width: 100, height: 20 });
    a.focus = Focus::Note;
    let height = |a: &zendo::app::App| {
        let area = layout(a).note_area().expect("the note pane shows");
        usize::from(read_plan(a, area).col.height)
    };
    let first = height(a.core());
    assert!(first > 3 && first < 20, "{first}");
    for step in 0..60 {
        key(&mut a, KeyCode::Down);
        let (row, scroll, h) = (a.reader.row(), a.reader.scroll(), height(a.core()));
        assert!(row >= scroll && row < scroll + h, "step {step}: row {row}, scroll {scroll}, height {h}");
    }
    assert!(a.reader.scroll() > 0 && a.reader.row() > first, "the view followed the cursor: row {}, scroll {}", a.reader.row(), a.reader.scroll());
    // A smaller terminal: the same holds after the message of the new size.
    a.send(Msg::Resize { width: 100, height: 10 });
    let (row, scroll, h) = (a.reader.row(), a.reader.scroll(), height(a.core()));
    assert!(row >= scroll && row < scroll + h, "after the resize: row {row}, scroll {scroll}, height {h}");
    let _ = std::fs::remove_dir_all(&root);
}

// LAYOUT-3, LAYOUT-4, FILES-55: before the first message with the size of the terminal, the
// model knows no size: the place where the user left a document stays as it was saved, and is
// not corrected for a screen that the terminal does not have.
#[tokio::test]
async fn no_scroll_is_corrected_before_the_size_is_known() {
    let body: String = (0..120).map(|n| format!("line {n}\n\n")).collect();
    let root = repo("layout-no-size", &[(A, &format!("# A\n\n{body}"))]);
    let left = {
        let mut a = app(&root);
        a.send(Msg::Resize { width: 100, height: 60 });
        a.focus = Focus::Note;
        (0..50).for_each(|_| key(&mut a, KeyCode::Down));
        draw(&mut a, 100, 60);
        a.tick();
        a.quit = true;
        assert!(a.settle_quit());
        (a.reader.scroll(), a.reader.row())
    };
    assert!(left.1 >= 50, "{left:?}");
    // The second start: the answers of the first commands come before a size.
    let mut a = app(&root);
    a.tick();
    assert_eq!((a.reader.scroll(), a.reader.row()), left, "the place of the last run, with no size yet");
    a.send(Msg::Resize { width: 100, height: 60 });
    assert_eq!((a.reader.scroll(), a.reader.row()), left, "the same terminal: the same place");
    let _ = std::fs::remove_dir_all(&root);
}

// MOUSE-2, MOUSE-7: a model, and no frame drawn. The click message names the text of the note
// and the cell inside it; `update` moves the cursor of the reader to that row and column. The
// message holds no place of the screen.
#[tokio::test]
async fn the_core_handles_a_click_without_a_frame() {
    use ratatui::crossterm::event::{KeyModifiers, MouseButton, MouseEventKind};
    use zendo::app::{Pointed, Target, Under};
    use zendo::text::select::Region;
    let body: String = (0..30).map(|n| format!("line {n} of the note\n\n")).collect();
    let root = repo("layout-click", &[(A, &format!("# A\n\n{body}"))]);
    let mut a = app(&root);
    a.send(Msg::Resize { width: 100, height: 30 });
    let rows = a.shown().text.clone();
    let row = rows.iter().position(|text| text.starts_with("line 3 ")).expect("the row of line 3");
    let under = |target: Target, x: u16, y: u16| Under { target, x, y, width: 76, height: 26 };
    let click = Pointed {
        kind: MouseEventKind::Down(MouseButton::Left),
        mods: KeyModifiers::NONE,
        under: vec![under(Target::Region(Region::Note), 5, row as u16), under(Target::Pane(Focus::Note), 17, row as u16)],
        moved: (0, 0),
    };
    a.send(Msg::Pointer(click));
    assert_eq!((a.reader.row(), a.reader.col()), (row, 5), "the cursor is on the cell of the click");
    assert_eq!(a.focus, Focus::Note);
    let _ = std::fs::remove_dir_all(&root);
}
