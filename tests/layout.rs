//! The geometry of the screen is a pure function of the model: `update` and the view take it
//! from the same function (chapter 6 of the zendo book).

mod common;

use common::*;
use zendo::app::{Focus, Mode, Msg};
use zendo::ui::{Base, Body, layout};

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
