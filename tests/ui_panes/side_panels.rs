//! The side panels beside the note and the class of the screen
//! (docs/zendo/panes/side-panels.md).
use crate::common;
use common::{app, draw, repo, saved};
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use ratatui::layout::Rect;
use std::fs;
use std::path::PathBuf;
use zendo::core::app::query;
use zendo::core::app::{Focus, Msg};
use zendo::core::docs::editor;
use zendo::core::docs::{PlainMsg, WorkPlain};
use zendo::core::ui::{Base, Body, layout};

use zendo::runtime::platform::Driver as App;

const A: &str = "docs/notes/2026-11-30-a.md";

/// The panes of the screen left to right, and the area of the theme picker.
fn screen(a: &mut App) -> (Vec<Focus>, Option<Rect>) {
    let Base::Rows(rows) = layout(a, editor::Pass::Front).base else {
        panic!("not the rows")
    };
    let Body::Panes(panes) = rows.body;
    (
        panes.into_iter().map(|(pane, _)| pane).collect(),
        rows.themes,
    )
}

/// A repository with a note open, in a terminal window `width` columns wide.
fn opened(name: &str, width: u16) -> (PathBuf, App) {
    let root = repo(name, &[(A, "# A\n\nfirst line\n")]);
    let mut a = app(&root);
    a.send(Msg::Resize { width, height: 40 });
    a.open_file(root.join(A));
    (root, a)
}

fn delta(a: &mut App) {
    a.docs_msg(PlainMsg::Work(WorkPlain::Toggle));
    a.settle();
}

// SIDE-1, SIDE-3: a standard screen shows one side panel on each side: the file tree on the left;
// the delta, opened last, on the right in the place of the chat, which stays open.
#[tokio::test]
async fn a_standard_screen_shows_one_side_panel_on_each_side() {
    let (root, mut a) = opened("side-standard", 150);
    a.toggle_tree();
    a.open_panel();
    delta(&mut a);
    assert_eq!(screen(&mut a).0, [Focus::Tree, Focus::Note, Focus::Delta]);
    assert!(query::agent(&a).view().shown(), "the chat stays open");
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// SIDE-2, SIDE-5, SIDE-6: a narrow screen shows the side panel that opened last, on either side;
// when it closes, the one before shows again.
#[tokio::test]
async fn a_narrow_screen_shows_the_side_panel_that_opened_last() {
    let (root, mut a) = opened("side-narrow", 100);
    a.open_panel();
    assert_eq!(screen(&mut a).0, [Focus::Note, Focus::Claude]);
    a.toggle_tree();
    assert_eq!(
        screen(&mut a).0,
        [Focus::Tree, Focus::Note],
        "the tree in the place of the chat"
    );
    a.toggle_tree();
    assert_eq!(
        screen(&mut a).0,
        [Focus::Note, Focus::Claude],
        "the chat again"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// SIDE-1, SIDE-3, LAYOUT-6: the theme picker is a side panel on the right of the note, in the
// place of the chat, with an area of its own.
#[tokio::test]
async fn the_theme_picker_is_a_side_panel() {
    let (root, mut a) = opened("side-theme", 150);
    a.open_panel();
    // The user goes to the note, whose `t` opens the theme picker.
    a.focus_on(Focus::Note);
    a.on_key(KeyEvent::from(KeyCode::Char('t')));
    a.settle();
    let (panes, themes) = screen(&mut a);
    assert_eq!(panes, [Focus::Note], "the chat gives its place");
    let (note, themes) = (
        layout(&a, editor::Pass::Front)
            .note_area()
            .expect("the note"),
        themes.expect("the picker"),
    );
    assert!(
        themes.x >= note.x + note.width,
        "the picker on the right of the note"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// SIDE-4, SIDE-5, SIDE-7: an ultrawide screen shows the open side panels together, the tree and
// the chat next to the note; a standard one the last of each side; wider again, all again.
#[tokio::test]
async fn an_ultrawide_screen_shows_the_side_panels_together() {
    let (root, mut a) = opened("side-ultrawide", 200);
    a.toggle_tree();
    a.open_panel();
    delta(&mut a);
    assert_eq!(
        screen(&mut a).0,
        [Focus::Tree, Focus::Note, Focus::Claude, Focus::Delta]
    );
    a.send(Msg::Resize {
        width: 150,
        height: 40,
    });
    assert_eq!(screen(&mut a).0, [Focus::Tree, Focus::Note, Focus::Delta]);
    a.send(Msg::Resize {
        width: 200,
        height: 40,
    });
    assert_eq!(screen(&mut a).0.len(), 4, "wider again: all show again");
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// SIDE-10, SIDE-11: the widths that the user gave the side panels can only lower their number:
// the panel opened first hides while the note has less than its least width; narrow widths show
// no more panels than the class holds.
#[tokio::test]
async fn the_widths_of_the_user_only_lower_the_number_of_side_panels() {
    let root = repo("side-widths", &[(A, "# A\n\nfirst line\n")]);
    // The widths that the user gave the panels in an earlier run, as the next start reads them;
    // the panes of the screen of `width` columns.
    let panes = |(tree, chat): (u16, u16), width: u16| {
        saved(&root, |state| {
            state.tree = true;
            state
                .widths
                .extend([("tree".to_string(), tree), ("chat".to_string(), chat)]);
        });
        let mut a = app(&root);
        a.send(Msg::Resize { width, height: 40 });
        a.open_file(root.join(A));
        a.open_panel();
        a.send(Msg::Resize { width, height: 40 });
        let panes = screen(&mut a).0;
        a.stop_all();
        panes
    };
    assert_eq!(
        panes((40, 55), 150),
        [Focus::Tree, Focus::Note, Focus::Claude],
        "they fit: 40 + 55 + 50"
    );
    assert_eq!(
        panes((40, 80), 150),
        [Focus::Note, Focus::Claude],
        "the tree, opened first, hides"
    );
    assert_eq!(
        panes((20, 20), 100).len(),
        2,
        "a narrow screen shows one side panel, whatever the widths"
    );
    let _ = fs::remove_dir_all(&root);
}

// SIDE-3, SIDE-10 (review R2A-11): the file tree and the delta at their default widths both show in
// a standard screen of 125 columns, where their least widths leave the note less than its own: the
// default widths give way, and no panel hides. With a width of the user that leaves the note less
// than its least width, the panel opened first hides.
#[tokio::test]
async fn side_panels_with_no_width_of_the_user_all_show() {
    for width in [120, 125, 133] {
        let (root, mut a) = opened(&format!("side-default-{width}"), width);
        a.toggle_tree();
        delta(&mut a);
        assert_eq!(
            screen(&mut a).0,
            [Focus::Tree, Focus::Note, Focus::Delta],
            "{width} columns: both show"
        );
        assert_eq!(
            widths(&mut a).iter().map(|(_, w)| w).sum::<u16>(),
            width,
            "the panes fill the screen"
        );
        // The user drags the edge of the tree 12 columns to the right: it has a width of the user.
        draw(&mut a, width, 40);
        let edge = a
            .screen()
            .pane_rects()
            .iter()
            .find(|(pane, _)| *pane == Focus::Note)
            .map(|(_, area)| area.x)
            .expect("the note");
        let mouse = |kind, column| MouseEvent {
            kind,
            column,
            row: 5,
            modifiers: KeyModifiers::NONE,
        };
        a.on_mouse(mouse(MouseEventKind::Down(MouseButton::Left), edge - 1));
        a.on_mouse(mouse(MouseEventKind::Drag(MouseButton::Left), edge + 11));
        a.on_mouse(mouse(MouseEventKind::Up(MouseButton::Left), edge + 11));
        let tree = query::state(&a)
            .widths
            .get("tree")
            .copied()
            .expect("the tree has a width of the user");
        // The drag gives the tree the columns that the note can give: the panel hides where its
        // width, the least width of the delta and of the note are more than the screen.
        let fits = tree + 56 + 50 <= width;
        assert_eq!(
            screen(&mut a).0.contains(&Focus::Tree),
            fits,
            "{width} columns, the tree {tree} wide: the tree, opened first, hides when the note has less than 50"
        );
        assert!(width == 133 || !fits, "{width} columns: the tree hides");
        a.stop_all();
        let _ = fs::remove_dir_all(&root);
    }
}

/// The panes of the screen with their widths, left to right.
fn widths(a: &mut App) -> Vec<(Focus, u16)> {
    let Base::Rows(rows) = layout(a, editor::Pass::Front).base else {
        panic!("not the rows")
    };
    let Body::Panes(panes) = rows.body;
    panes
        .into_iter()
        .map(|(pane, area)| (pane, area.width))
        .collect()
}

// SIDE-2, SIDE-8: a window too narrow for the least width of the note and of the side panel:
// the side panel that the user opens shows, the focus is in it, and the note has what is left.
#[tokio::test]
async fn a_side_panel_shows_in_a_window_too_narrow_for_it_and_the_note() {
    let (root, mut a) = opened("side-narrow-chat", 80);
    a.open_panel();
    assert_eq!(
        widths(&mut a),
        [(Focus::Note, 40), (Focus::Claude, 40)],
        "the chat in 80 columns"
    );
    assert_eq!(
        query::focus(&a),
        Focus::Claude,
        "the focus stays in the chat that opened"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
    let (root, mut a) = opened("side-narrow-delta", 100);
    delta(&mut a);
    assert_eq!(
        widths(&mut a),
        [(Focus::Note, 44), (Focus::Delta, 56)],
        "the delta in 100 columns"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
    let (root, mut a) = opened("side-narrow-tree", 70);
    a.toggle_tree();
    assert_eq!(
        widths(&mut a),
        [(Focus::Tree, 28), (Focus::Note, 42)],
        "the file tree in 70 columns"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// SIDE-2, SIDE-10: the widths of the user hide the side panels that opened first, never the one
// that opened last: it shows with its width, and the note gives its place when the side panel
// is as wide as the window; the note is back when the side panel closes.
#[tokio::test]
async fn the_side_panel_that_opened_last_shows_with_each_width_of_the_user() {
    let (root, mut a) = opened("side-last-stays", 200);
    a.open_panel();
    // The user makes the chat 120 columns wide in a wide window; then the window gets narrow.
    draw(&mut a, 200, 40);
    let edge = a
        .screen()
        .pane_rects()
        .iter()
        .find(|(pane, _)| *pane == Focus::Claude)
        .map(|(_, area)| area.x)
        .expect("the chat");
    let mouse = |kind, column| MouseEvent {
        kind,
        column,
        row: 5,
        modifiers: KeyModifiers::NONE,
    };
    a.on_mouse(mouse(MouseEventKind::Down(MouseButton::Left), edge));
    a.on_mouse(mouse(MouseEventKind::Drag(MouseButton::Left), 80));
    a.on_mouse(mouse(MouseEventKind::Up(MouseButton::Left), 80));
    a.send(Msg::Resize {
        width: 170,
        height: 40,
    });
    assert_eq!(widths(&mut a), [(Focus::Note, 50), (Focus::Claude, 120)]);
    a.send(Msg::Resize {
        width: 150,
        height: 40,
    });
    assert_eq!(
        widths(&mut a),
        [(Focus::Note, 30), (Focus::Claude, 120)],
        "the note has what is left"
    );
    a.send(Msg::Resize {
        width: 100,
        height: 40,
    });
    assert_eq!(
        widths(&mut a),
        [(Focus::Claude, 100)],
        "the note gives its place"
    );
    assert_eq!(query::focus(&a), Focus::Claude);
    // `esc` in the empty chat input closes the chat, and goes back to the note.
    a.on_key(KeyEvent::from(KeyCode::Esc));

    a.settle();
    assert_eq!(
        screen(&mut a).0,
        [Focus::Note],
        "the chat closed: the note is back"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}
