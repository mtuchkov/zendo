//! The tabs of the note pane (docs/zendo/panes/tabs.md): a link opens a tab, a second open shows
//! it, each agent session has its own tabs, and the keys and a click change the active tab.
mod common;
use common::*;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use std::path::{Path, PathBuf};
use zendo::app::{App, Focus, Mode};

/// A repository of this test in the folder of the tests, without what an earlier run left: `a.md`
/// links to `b.md` and to `outside`, a file out of the repository.
fn scratch(name: &str) -> PathBuf {
    let d = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("doc-tabs-{name}"));
    let _ = std::fs::remove_dir_all(&d);
    make_repo(&d.join("repo"));
    std::fs::write(d.join("outside.md"), "# Outside\n").unwrap();
    let a = format!("# A\n\nsee docs/b.md and {}\n", d.join("outside.md").display());
    for (p, text) in [("docs/a.md", a.as_str()), ("docs/b.md", "# B\n\nbee\n"), ("docs/c.md", "# C\n")] {
        std::fs::create_dir_all(d.join("repo").join(p).parent().unwrap()).unwrap();
        std::fs::write(d.join("repo").join(p), text).unwrap();
    }
    d
}

fn on_a(root: &Path) -> App {
    let mut a = app(root);
    a.open_file(root.join("docs/a.md"));
    a.focus = Focus::Note;
    a.tick();
    draw(&mut a, 120, 30);
    a
}

/// A ctrl-click on the char `at` of `text` on the screen.
fn ctrl_click(a: &mut App, text: &str, at: usize) {
    let rows = draw(a, 120, 30);
    let y = rows.iter().position(|r| r.contains(text)).unwrap_or_else(|| panic!("{text}: {rows:#?}"));
    let x = rows[y][..rows[y].find(text).unwrap()].chars().count() + at;
    for kind in [MouseEventKind::Down(MouseButton::Left), MouseEventKind::Up(MouseButton::Left)] {
        a.on_mouse(MouseEvent { kind, column: x as u16, row: y as u16, modifiers: KeyModifiers::CONTROL });
    }
    a.tick();
}

fn alt(a: &mut App, c: char) {
    a.on_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::ALT));
    a.tick();
}

fn tabs(a: &App) -> (Vec<String>, usize) {
    let t = a.tabs().cloned().unwrap_or_default();
    (t.docs.iter().map(|d| d.path.clone()).collect(), t.active)
}

fn current(a: &App) -> String {
    a.files.current().map(|p| p.display().to_string()).unwrap_or_default()
}

// TABS-1, TABS-2, TABS-5: a link opens a tab right of the active one; a second open shows it; the
// tab row shows the file names.
#[tokio::test]
async fn a_link_opens_a_tab_and_a_second_open_shows_it() {
    let d = scratch("open");
    let root = d.join("repo");
    let mut a = on_a(&root);
    ctrl_click(&mut a, "docs/b.md", 2);
    assert_eq!(tabs(&a), (vec!["docs/a.md".into(), "docs/b.md".into()], 1));
    let rows = draw(&mut a, 120, 30);
    assert!(rows[1].contains(" a.md ") && rows[1].contains(" b.md "), "{}", rows[1]);
    alt(&mut a, ',');
    assert!(current(&a).ends_with("docs/a.md"));
    ctrl_click(&mut a, "docs/b.md", 2);
    assert_eq!(tabs(&a), (vec!["docs/a.md".into(), "docs/b.md".into()], 1), "no new tab");
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-3: each agent session has its own tabs.
#[tokio::test]
async fn each_session_has_its_own_tabs() {
    let d = scratch("sessions");
    let root = d.join("repo");
    let mut a = on_a(&root);
    a.switch_session(1);
    a.tick();
    ctrl_click(&mut a, "docs/b.md", 2);
    assert_eq!(tabs(&a).0.len(), 2);
    a.switch_session(2);
    a.tick();
    assert_eq!(tabs(&a).0, ["docs/b.md"], "session 2 has the open document only");
    a.switch_session(1);
    a.tick();
    assert_eq!(tabs(&a), (vec!["docs/a.md".into(), "docs/b.md".into()], 1));
    assert!(current(&a).ends_with("docs/b.md"));
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-4, TABS-8, TABS-9, TABS-10: the file tree changes the active tab; `alt-.`, `alt-,`, `alt-w`
// and a click change the tabs; the last tab does not close.
#[tokio::test]
async fn the_keys_and_a_click_change_the_tabs() {
    let d = scratch("keys");
    let root = d.join("repo");
    let mut a = on_a(&root);
    ctrl_click(&mut a, "docs/b.md", 2);
    a.open_file(root.join("docs/c.md"));
    a.tick();
    assert_eq!(tabs(&a), (vec!["docs/a.md".into(), "docs/c.md".into()], 1), "the open changes the active tab");
    alt(&mut a, '.');
    assert!(current(&a).ends_with("docs/a.md"), "around the end");
    let rows = draw(&mut a, 120, 30);
    let x = rows[1].find(" c.md ").map(|i| rows[1][..i].chars().count() + 2).expect("the tab of c.md");
    for kind in [MouseEventKind::Down(MouseButton::Left), MouseEventKind::Up(MouseButton::Left)] {
        a.on_mouse(MouseEvent { kind, column: x as u16, row: 1, modifiers: KeyModifiers::NONE });
    }
    assert!(current(&a).ends_with("docs/c.md"), "the click");
    alt(&mut a, 'w');
    assert_eq!(tabs(&a), (vec!["docs/a.md".into()], 0));
    alt(&mut a, 'w');
    assert_eq!(tabs(&a).0.len(), 1, "the last tab stays");
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-6: a tab of a file outside the repository has the danger color of the theme.
#[tokio::test]
async fn a_tab_outside_the_repository_has_the_danger_color() {
    let d = scratch("outside");
    let root = d.join("repo");
    let mut a = on_a(&root);
    ctrl_click(&mut a, "outside.md", 2);
    assert!(current(&a).ends_with("outside.md"));
    let mut t = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 30)).unwrap();
    let last = std::mem::take(&mut a.frame);
    t.draw(|f| a.frame = zendo::ui::draw(f, &mut a, last)).unwrap();
    let buf = t.backend().buffer().clone();
    let x = (0..120).find(|&x| buf[(x, 1)].symbol() == "o" && buf[(x + 1, 1)].symbol() == "u").expect("the tab");
    assert_eq!(buf[(x, 1)].bg, a.theme().danger, "the active tab outside");
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-11: a change of the tab in write mode saves the document.
#[tokio::test]
async fn a_change_of_the_tab_saves_the_document() {
    let d = scratch("save");
    let root = d.join("repo");
    let mut a = on_a(&root);
    ctrl_click(&mut a, "docs/b.md", 2);
    key(&mut a, KeyCode::Char('i'));
    assert_eq!(a.mode, Mode::Write);
    typ(&mut a, "zz");
    alt(&mut a, ',');
    assert!(std::fs::read_to_string(root.join("docs/b.md")).unwrap().contains("zz"));
    assert!(current(&a).ends_with("docs/a.md"));
    let _ = std::fs::remove_dir_all(&d);
}

// TABS-13: the tabs stay after zendo quits.
#[tokio::test]
async fn the_tabs_stay_after_a_restart() {
    let d = scratch("restart");
    let root = d.join("repo");
    let mut a = on_a(&root);
    ctrl_click(&mut a, "docs/b.md", 2);
    drop(a);
    let a = app(&root);
    assert_eq!(tabs(&a), (vec!["docs/a.md".into(), "docs/b.md".into()], 1));
    let _ = std::fs::remove_dir_all(&d);
}
