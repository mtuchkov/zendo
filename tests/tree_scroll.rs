//! A long file tree: with every folder open, the keys and the wheel reach each row.

mod common;
use common::*;
use ratatui::crossterm::event::{KeyCode, KeyModifiers, MouseEvent, MouseEventKind};
use zendo::core::app::{Focus, Target};
use zendo::runtime::Driver as App;

const W: u16 = 140;
const H: u16 = 30;

/// 50 folders with 2 folders of 2 notes each: more than 300 rows when every folder is open.
fn files() -> Vec<(String, &'static str)> {
    let notes = |f: usize| ["a", "b"].into_iter().flat_map(move |d| (0..2).map(move |n| (format!("docs/f{f:02}/{d}/note-{n}.md"), "# N\n")));
    (0..50).flat_map(notes).collect()
}

/// A tree with every folder open, its pane focused.
fn long_tree(name: &str) -> (std::path::PathBuf, App) {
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
    a.docs.files.tree().rows().len()
}

/// Row `i` of the tree is on the screen.
fn on_screen(a: &App, i: usize) -> bool {
    a.place_of(&Target::TreeRow(i)).is_some()
}

fn wheel(a: &mut App, down: bool) {
    let r = a.screen().pane_rects().into_iter().find(|(p, _)| *p == Focus::Tree).map(|(_, r)| r).expect("the tree pane");
    let kind = if down { MouseEventKind::ScrollDown } else { MouseEventKind::ScrollUp };
    a.on_mouse(MouseEvent { kind, column: r.x + 4, row: r.y + 4, modifiers: KeyModifiers::NONE });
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
        assert_eq!(a.docs.files.tree().sel, i, "down selects the next row");
        assert!(on_screen(&a, i), "row {i} of {n} shows");
        key(&mut a, KeyCode::Down);
    }
    key(&mut a, KeyCode::Home);
    key(&mut a, KeyCode::End);
    draw(&mut a, W, H);
    assert_eq!(a.docs.files.tree().sel, n - 1, "end selects the last row");
    assert!(on_screen(&a, n - 1), "the last row shows");
    key(&mut a, KeyCode::Home);
    draw(&mut a, W, H);
    assert!(on_screen(&a, 0), "the first row shows");
    let _ = std::fs::remove_dir_all(&root);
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
    let sel = a.docs.files.tree().sel;
    for _ in 0..n {
        (0..n).filter(|i| on_screen(&a, *i)).for_each(|i| seen[i] = true);
        wheel(&mut a, true);
    }
    assert!(on_screen(&a, n - 1), "the wheel scrolls to the last row");
    assert_eq!(seen.iter().position(|s| !s), None, "each row shows on the way down");
    assert_eq!(a.docs.files.tree().sel, sel, "the selection stays on its row");
    assert!(!on_screen(&a, sel), "off the screen");
    key(&mut a, KeyCode::Down);
    draw(&mut a, W, H);
    assert!(on_screen(&a, a.docs.files.tree().sel), "a key shows the selection again");
    for _ in 0..n {
        wheel(&mut a, false);
    }
    assert!(on_screen(&a, 0), "the wheel scrolls back to the first row");
    let _ = std::fs::remove_dir_all(&root);
}
