//! A long file tree: with every folder open, the keys and the wheel reach each row.

use crate::common;
use common::{app, draw, key, repo, typ};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseEvent, MouseEventKind};
use std::fs;
use std::path::PathBuf;
use zendo::core::app::query;
use zendo::core::app::{Focus, Target};
use zendo::runtime::platform::Driver as App;

const W: u16 = 140;
const H: u16 = 30;

/// 50 folders with 2 folders of 2 notes each: more than 300 rows when every folder is open.
fn files() -> Vec<(String, &'static str)> {
    let notes = |f: usize| {
        ["a", "b"].into_iter().flat_map(move |d| {
            (0..2).map(move |n| (format!("docs/f{f:02}/{d}/note-{n}.md"), "# N\n"))
        })
    };
    (0..50).flat_map(notes).collect()
}

/// A tree with every folder open, its pane focused.
fn long_tree(name: &str) -> (PathBuf, App) {
    let files = files();
    let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (p.as_str(), *t)).collect();
    let root = repo(name, &files);
    let mut a = app(&root);
    a.toggle_tree();
    draw(&mut a, W, H);
    a.focus_on(Focus::Tree);
    key(&mut a, KeyCode::Char('*'));
    draw(&mut a, W, H);
    (root, a)
}

fn rows(a: &App) -> usize {
    query::docs(a).tree_view().rows.len()
}

/// Row `i` of the tree is on the screen.
fn on_screen(a: &App, i: usize) -> bool {
    a.place_of(&Target::TreeRow(i)).is_some()
}

fn wheel(a: &mut App, down: bool) {
    let r = a
        .screen()
        .pane_rects()
        .into_iter()
        .find(|(p, _)| *p == Focus::Tree)
        .map(|(_, r)| r)
        .expect("the tree pane");
    let kind = if down {
        MouseEventKind::ScrollDown
    } else {
        MouseEventKind::ScrollUp
    };
    a.on_mouse(MouseEvent {
        kind,
        column: r.x + 4,
        row: r.y + 4,
        modifiers: KeyModifiers::NONE,
    });
    draw(a, W, H);
}

// FILES-57, FILES-88, LAYOUT-3: with every folder open, `down` reaches each row, and the row shows; `end`
// selects the last row and shows it; `home` shows the first row again.
#[test]
fn the_keys_reach_every_row_of_a_long_tree() {
    let (root, mut a) = long_tree("tree-scroll-keys");
    let n = rows(&a);
    assert!(n > 300, "every folder is open: {n} rows");
    key(&mut a, KeyCode::Home);
    for i in 0..n {
        draw(&mut a, W, H);
        assert_eq!(
            query::docs(&a).tree_view().sel,
            i,
            "down selects the next row"
        );
        assert!(on_screen(&a, i), "row {i} of {n} shows");
        key(&mut a, KeyCode::Down);
    }
    key(&mut a, KeyCode::Home);
    key(&mut a, KeyCode::End);
    draw(&mut a, W, H);
    assert_eq!(
        query::docs(&a).tree_view().sel,
        n - 1,
        "end selects the last row"
    );
    assert!(on_screen(&a, n - 1), "the last row shows");
    key(&mut a, KeyCode::Home);
    draw(&mut a, W, H);
    assert!(on_screen(&a, 0), "the first row shows");
    let _ = fs::remove_dir_all(&root);
}

// FILES-57, FILES-88, FILES-89, PANES-14: with every folder open, the wheel scrolls the rows of
// the tree to its last row and back, and each row shows on the way; the selection stays on its row,
// also off the screen, until a key of the tree shows it again.
#[test]
fn the_wheel_reaches_every_row_of_a_long_tree() {
    let (root, mut a) = long_tree("tree-scroll-wheel");
    let n = rows(&a);
    key(&mut a, KeyCode::Home);
    draw(&mut a, W, H);
    let mut seen = vec![false; n];
    let sel = query::docs(&a).tree_view().sel;
    for _ in 0..n {
        (0..n)
            .filter(|i| on_screen(&a, *i))
            .for_each(|i| seen[i] = true);
        wheel(&mut a, true);
    }
    assert!(on_screen(&a, n - 1), "the wheel scrolls to the last row");
    assert_eq!(
        seen.iter().position(|s| !s),
        None,
        "each row shows on the way down"
    );
    assert_eq!(
        query::docs(&a).tree_view().sel,
        sel,
        "the selection stays on its row"
    );
    assert!(!on_screen(&a, sel), "off the screen");
    key(&mut a, KeyCode::Down);
    draw(&mut a, W, H);
    assert!(
        on_screen(&a, query::docs(&a).tree_view().sel),
        "a key shows the selection again"
    );
    for _ in 0..n {
        wheel(&mut a, false);
    }
    assert!(on_screen(&a, 0), "the wheel scrolls back to the first row");
    let _ = fs::remove_dir_all(&root);
}

/// The wheel down until the selection is off the screen.
fn wheel_away(a: &mut App) {
    while on_screen(a, query::docs(a).tree_view().sel) {
        wheel(a, true);
    }
}

// FILES-90: a key of the tree that does not move the selection shows it again after the wheel.
#[test]
fn a_key_that_keeps_the_selection_shows_it_again() {
    let (root, mut a) = long_tree("tree-scroll-key");
    key(&mut a, KeyCode::Home);
    draw(&mut a, W, H);
    wheel_away(&mut a);
    key(&mut a, KeyCode::Up);
    draw(&mut a, W, H);
    assert_eq!(query::docs(&a).tree_view().sel, 0);
    assert!(on_screen(&a, 0), "the first row shows again");
    let _ = fs::remove_dir_all(&root);
}

// FILES-88, LAYOUT-3: a selection that the keys moved stays on the screen when the tree gets lower.
#[test]
fn a_lower_tree_keeps_the_selection_of_the_keys() {
    let (root, mut a) = long_tree("tree-scroll-lower");
    (0..25).for_each(|_| key(&mut a, KeyCode::Down));
    draw(&mut a, W, H);
    draw(&mut a, W, 16);
    assert!(
        a.place_of(&Target::TreeRow(query::docs(&a).tree_view().sel))
            .is_some(),
        "the selection shows in a lower tree"
    );
    let _ = fs::remove_dir_all(&root);
}

// FILES-58, FILES-90: the tree hidden and shown again shows the row of the open document, also when
// the wheel scrolled it away.
#[test]
fn a_tree_shown_again_shows_the_open_document() {
    let (root, mut a) = long_tree("tree-scroll-again");
    a.open_file(root.join("docs/f00/a/note-0.md"));
    draw(&mut a, W, H);
    let sel = query::docs(&a).tree_view().sel;
    wheel_away(&mut a);
    a.toggle_tree();
    draw(&mut a, W, H);
    a.toggle_tree();
    draw(&mut a, W, H);
    assert_eq!(query::docs(&a).tree_view().sel, sel);
    assert!(on_screen(&a, sel), "the row of the open document shows");
    let _ = fs::remove_dir_all(&root);
}

// FILES-90: a key of the name filter shows the selection after the wheel.
#[test]
fn a_filter_key_shows_the_selection() {
    let (root, mut a) = long_tree("tree-scroll-filter");
    key(&mut a, KeyCode::Home);
    draw(&mut a, W, H);
    wheel_away(&mut a);
    key(&mut a, KeyCode::Char('`'));
    typ(&mut a, "note");
    draw(&mut a, W, H);
    assert!(
        on_screen(&a, query::docs(&a).tree_view().sel),
        "the match shows"
    );
    wheel_away(&mut a);
    key(&mut a, KeyCode::Up);
    draw(&mut a, W, H);
    assert!(
        on_screen(&a, query::docs(&a).tree_view().sel),
        "a key of the filter shows the match again"
    );
    let _ = fs::remove_dir_all(&root);
}

// FILES-90: Enter on a selection that the wheel scrolled off the screen only shows it; the next
// Enter opens it.
#[test]
fn enter_on_a_hidden_selection_shows_it_first() {
    let (root, mut a) = long_tree("tree-scroll-enter");
    key(&mut a, KeyCode::Home);
    while query::docs(&a)
        .tree_view()
        .file
        .is_none_or(|f| f.extension().is_none_or(|x| x != "md"))
    {
        key(&mut a, KeyCode::Down);
    }
    draw(&mut a, W, H);
    let (sel, before) = (
        query::docs(&a).tree_view().sel,
        query::docs(&a).library_view().current.cloned(),
    );
    let file = query::docs(&a).tree_view().file.expect("a note row");
    wheel_away(&mut a);
    key(&mut a, KeyCode::Enter);
    draw(&mut a, W, H);
    assert_eq!(
        (
            query::docs(&a).tree_view().sel,
            query::docs(&a).library_view().current.cloned()
        ),
        (sel, before),
        "the first Enter only shows the row"
    );
    assert!(on_screen(&a, sel), "the row shows");
    key(&mut a, KeyCode::Enter);
    a.tick();
    assert_eq!(
        query::docs(&a).library_view().current,
        Some(&root.join(file)),
        "the second Enter opens it"
    );
    let _ = fs::remove_dir_all(&root);
}

// FILES-90: an edit of the filter text by a key of the text box shows the first match after the
// wheel, and Enter in the filter on a match that the wheel scrolled away only shows it.
#[test]
fn the_filter_shows_a_hidden_match_first() {
    let (root, mut a) = long_tree("tree-scroll-filter-edit");
    key(&mut a, KeyCode::Char('`'));
    typ(&mut a, "no te");
    draw(&mut a, W, H);
    wheel_away(&mut a);
    a.on_key(KeyEvent::new(KeyCode::Char('w'), KeyModifiers::CONTROL));
    draw(&mut a, W, H);
    assert!(
        on_screen(&a, query::docs(&a).tree_view().sel),
        "an edit of the text shows the first match"
    );
    wheel_away(&mut a);
    let before = query::docs(&a).library_view().current.cloned();
    key(&mut a, KeyCode::Enter);
    draw(&mut a, W, H);
    assert_eq!(
        query::docs(&a).library_view().current.cloned(),
        before,
        "the first Enter only shows the match"
    );
    assert!(
        on_screen(&a, query::docs(&a).tree_view().sel),
        "the match shows"
    );
    let _ = fs::remove_dir_all(&root);
}

// FILES-90: Enter on a selection that the wheel moved a little, still on the screen, opens at once.
#[test]
fn enter_on_a_selection_still_on_the_screen_opens_it() {
    let (root, mut a) = long_tree("tree-scroll-enter-near");
    key(&mut a, KeyCode::Home);
    while query::docs(&a)
        .tree_view()
        .file
        .is_none_or(|f| f.extension().is_none_or(|x| x != "md"))
    {
        key(&mut a, KeyCode::Down);
    }
    (0..3).for_each(|_| key(&mut a, KeyCode::Down));
    draw(&mut a, W, H);
    while query::docs(&a)
        .tree_view()
        .file
        .is_none_or(|f| f.extension().is_none_or(|x| x != "md"))
    {
        key(&mut a, KeyCode::Down);
    }
    draw(&mut a, W, H);
    let file = query::docs(&a).tree_view().file.expect("a note row");
    wheel(&mut a, true);
    assert!(
        on_screen(&a, query::docs(&a).tree_view().sel),
        "still on the screen"
    );
    key(&mut a, KeyCode::Enter);
    a.tick();
    assert_eq!(
        query::docs(&a).library_view().current,
        Some(&root.join(file)),
        "Enter opens it at once"
    );
    let _ = fs::remove_dir_all(&root);
}

// FILES-58, FILES-90: a document that opens while the filter is on shows the selection again.
#[test]
fn an_open_document_shows_the_selection_while_filtering() {
    let (root, mut a) = long_tree("tree-scroll-filter-open");
    key(&mut a, KeyCode::Char('`'));
    typ(&mut a, "note");
    draw(&mut a, W, H);
    wheel_away(&mut a);
    a.open_file(root.join("docs/f49/b/note-1.md"));
    draw(&mut a, W, H);
    assert!(
        on_screen(&a, query::docs(&a).tree_view().sel),
        "the selection shows"
    );
    let _ = fs::remove_dir_all(&root);
}

// FILES-89, FILES-90: after a document opened while the filter is on, the wheel scrolls again.
#[test]
fn the_wheel_scrolls_after_an_open_while_filtering() {
    let (root, mut a) = long_tree("tree-scroll-filter-wheel");
    key(&mut a, KeyCode::Char('`'));
    typ(&mut a, "note");
    draw(&mut a, W, H);
    a.open_file(root.join("docs/f00/a/note-0.md"));
    draw(&mut a, W, H);
    key(&mut a, KeyCode::Home);
    draw(&mut a, W, H);
    (0..10).for_each(|_| wheel(&mut a, true));
    assert!(
        query::docs(&a).tree_view().scroll > 0,
        "the wheel scrolls the rows"
    );
    let _ = fs::remove_dir_all(&root);
}
