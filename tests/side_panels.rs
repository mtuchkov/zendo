//! The side panels beside the note and the class of the screen
//! (docs/zendo/panes/side-panels.md).

mod common;
use common::*;
use ratatui::layout::Rect;
use zendo::core::app::{Focus, Msg};
use zendo::runtime::Driver as App;
use zendo::core::ui::{Base, Body, layout};

const A: &str = "docs/notes/2026-11-30-a.md";

/// The panes of the screen left to right, and the area of the theme picker.
fn screen(a: &mut App) -> (Vec<Focus>, Option<Rect>) {
    let Base::Rows(rows) = layout(a).base else { panic!("not the rows") };
    let Body::Panes(panes) = rows.body;
    (panes.into_iter().map(|(pane, _)| pane).collect(), rows.themes)
}

/// A repository with a note open, in a terminal window `width` columns wide.
fn opened(name: &str, width: u16) -> (std::path::PathBuf, App) {
    let root = repo(name, &[(A, "# A\n\nfirst line\n")]);
    let mut a = app(&root);
    a.send(Msg::Resize { width, height: 40 });
    a.open_file(root.join(A));
    (root, a)
}

fn delta(a: &mut App) {
    a.step(zendo::core::work::toggle_delta);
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
    assert!(a.agent.view.shown(), "the chat stays open");
    a.stop_all();
    let _ = std::fs::remove_dir_all(&root);
}

// SIDE-2, SIDE-5, SIDE-6: a narrow screen shows the side panel that opened last, on either side;
// when it closes, the one before shows again.
#[tokio::test]
async fn a_narrow_screen_shows_the_side_panel_that_opened_last() {
    let (root, mut a) = opened("side-narrow", 100);
    a.open_panel();
    assert_eq!(screen(&mut a).0, [Focus::Note, Focus::Claude]);
    a.toggle_tree();
    assert_eq!(screen(&mut a).0, [Focus::Tree, Focus::Note], "the tree in the place of the chat");
    a.toggle_tree();
    assert_eq!(screen(&mut a).0, [Focus::Note, Focus::Claude], "the chat again");
    a.stop_all();
    let _ = std::fs::remove_dir_all(&root);
}

// SIDE-1, SIDE-3, LAYOUT-6: the theme picker is a side panel on the right of the note, in the
// place of the chat, with an area of its own.
#[tokio::test]
async fn the_theme_picker_is_a_side_panel() {
    let (root, mut a) = opened("side-theme", 150);
    a.open_panel();
    a.step(|app, cmds| zendo::core::app::modes::picker_msg(app, cmds, zendo::core::picker::Msg::Open));
    a.settle();
    let (panes, themes) = screen(&mut a);
    assert_eq!(panes, [Focus::Note], "the chat gives its place");
    let (note, themes) = (layout(&a).note_area().expect("the note"), themes.expect("the picker"));
    assert!(themes.x >= note.x + note.width, "the picker on the right of the note");
    a.stop_all();
    let _ = std::fs::remove_dir_all(&root);
}

// SIDE-4, SIDE-5, SIDE-7: an ultrawide screen shows the open side panels together, the tree and
// the chat next to the note; a standard one the last of each side; wider again, all again.
#[tokio::test]
async fn an_ultrawide_screen_shows_the_side_panels_together() {
    let (root, mut a) = opened("side-ultrawide", 200);
    a.toggle_tree();
    a.open_panel();
    delta(&mut a);
    assert_eq!(screen(&mut a).0, [Focus::Tree, Focus::Note, Focus::Claude, Focus::Delta]);
    a.send(Msg::Resize { width: 150, height: 40 });
    assert_eq!(screen(&mut a).0, [Focus::Tree, Focus::Note, Focus::Delta]);
    a.send(Msg::Resize { width: 200, height: 40 });
    assert_eq!(screen(&mut a).0.len(), 4, "wider again: all show again");
    a.stop_all();
    let _ = std::fs::remove_dir_all(&root);
}

// SIDE-10, SIDE-11: the widths that the user gave the side panels can only lower their number:
// the panel opened first hides while the note has less than its least width; narrow widths show
// no more panels than the class holds.
#[tokio::test]
async fn the_widths_of_the_user_only_lower_the_number_of_side_panels() {
    let (root, mut a) = opened("side-widths", 150);
    a.toggle_tree();
    a.open_panel();
    a.arrange(|app| app.state.widths.insert("tree".into(), 40));
    a.arrange(|app| app.state.widths.insert("chat".into(), 55));
    a.send(Msg::Resize { width: 150, height: 40 });
    assert_eq!(screen(&mut a).0, [Focus::Tree, Focus::Note, Focus::Claude], "they fit: 40 + 55 + 50");
    a.arrange(|app| app.state.widths.insert("chat".into(), 80));
    a.send(Msg::Resize { width: 150, height: 40 });
    assert_eq!(screen(&mut a).0, [Focus::Note, Focus::Claude], "the tree, opened first, hides");
    a.arrange(|app| app.state.widths.insert("tree".into(), 20));
    a.arrange(|app| app.state.widths.insert("chat".into(), 20));
    a.send(Msg::Resize { width: 100, height: 40 });
    assert_eq!(screen(&mut a).0.len(), 2, "a narrow screen shows one side panel, whatever the widths");
    a.stop_all();
    let _ = std::fs::remove_dir_all(&root);
}
