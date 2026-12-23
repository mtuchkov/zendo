//! The list of the find panel with the mouse and by pages (docs/zendo/find-list.md): in each mode a
//! click on a row opens it and the wheel moves the selection; `PageUp` and `PageDown` page the
//! list by the rows that the screen shows, and a page step skips no row that was visible. The
//! Symbols tab has its tests in `tests/code_nav/code_navigation.rs`.
use crate::common;
use common::{app, draw, key, repo, typ};
use ratatui::crossterm::event::{
    KeyCode, KeyEvent, KeyModifiers, MouseButton, MouseEvent, MouseEventKind,
};
use std::fs;
use std::path::{Path, PathBuf};
use zendo::core::app::overlays::Overlay;
use zendo::core::app::query;
use zendo::core::docs::find::FindMode;
use zendo::runtime::platform::Driver as App;

/// The screen of the tests: the list stands beside the preview.
const SCREEN: (u16, u16) = (160, 40);

/// The columns of the list on the screen: the preview starts right of them.
const LIST: usize = 72;

fn alt(a: &mut App, c: char) {
    a.on_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::ALT));
}

fn mouse(a: &mut App, kind: MouseEventKind, (x, y): (usize, usize)) {
    a.on_mouse(MouseEvent {
        kind,
        column: x as u16,
        row: y as u16,
        modifiers: KeyModifiers::NONE,
    });
    a.tick();
}

/// The rows of the list on the screen, the columns of the list only.
fn list_rows(a: &mut App) -> Vec<String> {
    draw(a, SCREEN.0, SCREEN.1)
        .into_iter()
        .map(|r| r.chars().take(LIST).collect())
        .collect()
}

/// The cell of the list on the screen that shows `text`: below the row of the modes of the panel,
/// not in the tab row.
fn cell_of(a: &mut App, text: &str) -> (usize, usize) {
    let rows = list_rows(a);
    let modes = rows
        .iter()
        .position(|r| r.contains(" tab "))
        .unwrap_or_else(|| panic!("the modes: {rows:#?}"));
    let y = (modes..rows.len())
        .find(|y| rows[*y].contains(text))
        .unwrap_or_else(|| panic!("{text}: {rows:#?}"));
    (
        rows[y][..rows[y].find(text).unwrap()].chars().count() + 1,
        y,
    )
}

fn selected(a: &App) -> usize {
    query::docs(a).find_view().sel
}

/// The path of the item `i` of the list, from the repository.
fn item(a: &App, root: &Path, i: usize) -> String {
    query::docs(a).find_view().rows[i]
        .path
        .strip_prefix(root)
        .unwrap()
        .display()
        .to_string()
}

/// The panel opens, the query `q` runs, and `tabs` presses of `tab` from Docs reach the mode.
fn panel(a: &mut App, q: &str, tabs: usize) {
    alt(a, '/');
    typ(a, q);
    a.settle_find();
    (0..tabs).for_each(|_| key(a, KeyCode::Tab));
}

const MODES: [(&str, &str); 8] = [
    ("docs/find.md", "# Find\n\nThe panel.\n"),
    ("docs/finder.md", "# Finder\n\nThe other.\n"),
    ("src/find.rs", "fn find() {}\n"),
    ("src/finder.rs", "fn finder() {}\n"),
    ("docs/notes/2026-11-17-find-idea.md", "# Idea\n\nAn idea.\n"),
    ("docs/notes/2026-11-18-find-plan.md", "# Plan\n\nA plan.\n"),
    ("docs/notes/2026-11-19-find-more.md", "# More\n\nMore.\n"),
    ("docs/other.md", "# Other\n\nNothing.\n"),
];

// FIND-78, FIND-79: in each mode, Docs, Code, All and Notes, the wheel over the list moves the
// selection and a click on a row opens its item, as `enter` does.
#[tokio::test]
async fn the_mouse_works_in_every_mode() {
    let root = repo("find-list-mouse", &MODES);
    let mut a = app(&root);
    for (tabs, mode) in [
        FindMode::Docs,
        FindMode::Code,
        FindMode::All,
        FindMode::Notes,
    ]
    .into_iter()
    .enumerate()
    {
        panel(&mut a, "find", tabs);
        assert_eq!(query::docs(&a).find_view().mode, mode);
        assert!(
            query::docs(&a).find_view().rows.len() >= 2,
            "{mode:?}: two rows at least"
        );
        let (first, second) = (item(&a, &root, 0), item(&a, &root, 1));
        let at = cell_of(&mut a, &first);
        mouse(&mut a, MouseEventKind::ScrollDown, at);
        let down = selected(&a);
        assert!(down > 0, "{mode:?}: the wheel moves the selection down");
        mouse(&mut a, MouseEventKind::ScrollUp, at);
        assert!(selected(&a) < down, "{mode:?}: and up");
        let row = cell_of(&mut a, &second);
        mouse(&mut a, MouseEventKind::Down(MouseButton::Left), row);
        mouse(&mut a, MouseEventKind::Up(MouseButton::Left), row);
        assert!(
            !query::overlays(&a).has(Overlay::Find),
            "{mode:?}: the click opened the row"
        );
        assert_eq!(
            query::docs(&a).library_view().current,
            Some(&root.join(&second)),
            "{mode:?}"
        );
    }
    let _ = fs::remove_dir_all(&root);
}

/// 30 docs that the query `tea` finds in their text, each with two lines of its snippet: each
/// result takes three rows of the list.
fn teas() -> Vec<(String, String)> {
    (0..30)
        .map(|n| {
            (
                format!("docs/d{n:02}.md"),
                format!("# Doc {n:02}\n\ntea {n:02} one\n\ntea {n:02} two\n"),
            )
        })
        .collect()
}

/// The rows of the whole list, in its order, by what each shows: the path of a result, then the
/// lines of its snippet.
fn whole_list(a: &App, root: &Path) -> Vec<String> {
    let items = query::docs(a).find_view().rows;
    (0..items.len())
        .flat_map(|i| {
            [
                item(a, root, i),
                items[i].snippets[0].text.to_string(),
                items[i].snippets[1].text.to_string(),
            ]
        })
        .collect()
}

/// The rows of the whole list that the screen shows, by their place in it.
fn visible(a: &mut App, whole: &[String]) -> Vec<usize> {
    let rows = list_rows(a);
    rows.iter()
        .filter_map(|r| whole.iter().position(|w| r.contains(w.as_str())))
        .collect()
}

// FIND-80, FIND-81: a result with the lines of its snippet counts by its rows on the screen: a
// page step moves the selection by several results and skips no row that was visible, down and
// up.
#[tokio::test]
async fn a_page_step_skips_no_visible_row() {
    let owned = teas();
    let files: Vec<(&str, &str)> = owned
        .iter()
        .map(|(p, t)| (p.as_str(), t.as_str()))
        .collect();
    let root = repo("find-list-pages", &files);
    let mut a = app(&root);
    panel(&mut a, "tea", 0);
    let whole = whole_list(&a, &root);
    assert_eq!(whole.len(), 90, "{whole:?}");
    for (code, down) in [
        (KeyCode::PageDown, true),
        (KeyCode::PageDown, true),
        (KeyCode::PageUp, false),
        (KeyCode::PageUp, false),
    ] {
        let (before, sel) = (visible(&mut a, &whole), selected(&a));
        key(&mut a, code);
        let after = visible(&mut a, &whole);
        let (first, last) = (
            |v: &[usize]| v.iter().min().copied().unwrap_or(0),
            |v: &[usize]| v.iter().max().copied().unwrap_or(0),
        );
        let moved = selected(&a).abs_diff(sel);
        assert!(
            moved > 1,
            "{code:?}: a page moves by several results, not {moved}"
        );
        if down {
            assert!(
                first(&after) <= last(&before) + 1,
                "{code:?} skipped rows: before {before:?}, after {after:?}"
            );
        } else {
            assert!(
                last(&after) + 1 >= first(&before),
                "{code:?} skipped rows: before {before:?}, after {after:?}"
            );
        }
    }
    let _ = fs::remove_dir_all(&root);
}

// FIND-80: where each result takes one row, as in Code mode, a page step moves the selection by
// the rows that the list shows.
#[tokio::test]
async fn a_page_of_one_row_results_is_the_rows_of_the_list() {
    let owned: Vec<(String, String)> = (0..60)
        .map(|n| (format!("src/f{n:02}.rs"), "fn f() {}\n".to_string()))
        .collect();
    let files: Vec<(&str, &str)> = owned
        .iter()
        .map(|(p, t)| (p.as_str(), t.as_str()))
        .collect();
    let root = repo("find-list-rows", &files);
    let mut a = app(&root);
    panel(&mut a, "src", 1);
    assert_eq!(query::docs(&a).find_view().mode, FindMode::Code);
    let shown = list_rows(&mut a)
        .iter()
        .filter(|r| r.contains("src/f"))
        .count();
    assert!(
        shown > 5 && shown < 60,
        "the list shows a part of the results: {shown}"
    );
    key(&mut a, KeyCode::PageDown);
    assert_eq!(selected(&a), shown, "a page of the rows on the screen");
    key(&mut a, KeyCode::PageUp);
    assert_eq!(selected(&a), 0);
    let _ = fs::remove_dir_all(&root);
}

/// The panel open with the query `zebra` in a repository of three files, with the settings
/// `settings` of `[find]`.
fn with_more(name: &str, files: &[(&str, &str)], settings: &str) -> (PathBuf, App) {
    let root = repo(name, files);
    fs::write(
        root.join("zendo-config.toml"),
        format!("[find]\n{settings}"),
    )
    .unwrap();
    let mut a = app(&root);
    panel(&mut a, "zebra", 0);
    assert!(
        query::docs(&a).find_view().more.is_some(),
        "the row that searches more"
    );
    (root, a)
}

/// A click on the row that searches more.
fn click_more(a: &mut App) {
    let at = cell_of(a, "to search more");
    mouse(a, MouseEventKind::Down(MouseButton::Left), at);
    mouse(a, MouseEventKind::Up(MouseButton::Left), at);
    a.settle_find();
}

// FIND-65, FIND-66, FIND-78: in dir a click on the row that searches more adds the next page, as
// `enter` does, and opens no file.
#[tokio::test]
async fn a_click_on_the_more_row_in_dir_adds_the_next_page() {
    let files = [
        ("a.md", "# A\n\nzebra\n"),
        ("b.md", "# B\n\nzebra\n"),
        ("c.md", "# C\n\nzebra\n"),
    ];
    let (root, mut a) = with_more("find-list-more-dir", &files, "sort = \"dir\"\npage = 2\n");
    assert_eq!(query::docs(&a).find_view().rows.len(), 2);
    click_more(&mut a);
    assert_eq!(query::docs(&a).find_view().rows.len(), 3, "the next page");
    assert!(query::overlays(&a).has(Overlay::Find), "no file opens");
    let _ = fs::remove_dir_all(&root);
}

// FIND-63, FIND-64, FIND-78: in rank a click on the row that searches more switches the order to
// dir, as `enter` does.
#[tokio::test]
async fn a_click_on_the_more_row_in_rank_switches_to_dir() {
    let files = [
        ("zebra-a.md", "# A\n"),
        ("zebra-b.md", "# B\n"),
        ("zebra-c.md", "# C\n"),
    ];
    let (root, mut a) = with_more("find-list-more-rank", &files, "rank_by_path = 2\n");
    click_more(&mut a);
    assert_eq!(query::docs(&a).find_view().order, "dir");
    assert!(query::overlays(&a).has(Overlay::Find), "no file opens");
    let _ = fs::remove_dir_all(&root);
}
