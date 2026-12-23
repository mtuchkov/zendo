//! Find: pages (docs/zendo/find-pages.md): the order dir searches the files in the order of the
//! paths, a page at a time. The search runs on a worker: `settle_find` waits for it.
use crate::common;
use common::{app, draw, key, repo, typ};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::fs;
use std::path::{Path, PathBuf};
use zendo::core::app::query;
use zendo::core::app::{Focus, overlays};
use zendo::core::docs::find::FindMode;
use zendo::runtime::platform::Driver as App;

fn alt(a: &mut App, c: char) {
    a.on_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::ALT));
}

/// The paths of the list, relative to the repository.
fn listed(a: &App, root: &Path) -> Vec<String> {
    query::docs(a)
        .find_view()
        .rows
        .iter()
        .map(|i| i.path.strip_prefix(root).unwrap().display().to_string())
        .collect()
}

/// The files of the list with matches in the text that the search told, relative to the
/// repository: a match that the search did not send shows in no row.
fn searched(a: &App, root: &Path) -> Vec<String> {
    let view = query::docs(a).find_view();
    let hits = view.rows.iter().filter(|row| !row.snippets.is_empty());
    let mut hits: Vec<String> = hits
        .map(|row| row.path.strip_prefix(root).unwrap().display().to_string())
        .collect();
    hits.sort();
    hits
}

/// The repository with `files`, the order dir and a page of `page` files, the panel open with the
/// query `zebra`.
fn paged(name: &str, files: &[(&str, &str)], page: usize) -> (PathBuf, App) {
    let root = repo(name, files);
    fs::write(
        root.join("zendo-config.toml"),
        format!("[find]\nsort = \"dir\"\npage = {page}\n"),
    )
    .unwrap();
    let mut a = app(&root);
    alt(&mut a, '/');
    typ(&mut a, "zebra");
    a.settle_find();
    (root, a)
}

/// The mode row of the panel.
fn mode_row(a: &mut App) -> String {
    draw(a, 140, 40)
        .into_iter()
        .find(|r| r.contains("Notes") && r.contains("All"))
        .unwrap_or_default()
}

/// The screen has the last row that searches more in dir.
fn more_row(a: &mut App) -> bool {
    draw(a, 140, 40)
        .iter()
        .any(|l| l.contains("enter to search more") && !l.contains("directory order"))
}

/// Open the last row of the list, and wait for the search.
fn open_last(a: &mut App) {
    for _ in 0..=query::docs(a).find_view().rows.len() {
        key(a, KeyCode::Down);
    }
    key(a, KeyCode::Enter);
    a.settle_find();
}

// FIND-62, FIND-65, FIND-66: dir lists a page in the order of the paths, with `+` and the row that
// searches more; opening it adds the next page below the list and selects its first row.
#[tokio::test]
async fn dir_comes_in_pages_in_the_order_of_the_paths() {
    let files = [
        ("a/b.md", "# B\n\nzebra\n"),
        ("a-c.md", "# C\n\nzebra\n"),
        ("d.md", "# D\n\nzebra\n"),
    ];
    let (root, mut a) = paged("find-pages-pages", &files, 2);
    assert_eq!(listed(&a, &root), vec!["a/b.md", "a-c.md"]);
    assert!(more_row(&mut a), "the row that searches more");
    let row = mode_row(&mut a);
    assert!(row.contains("Docs 2+"), "{row}");
    open_last(&mut a);
    assert_eq!(listed(&a, &root), vec!["a/b.md", "a-c.md", "d.md"]);
    assert_eq!(
        query::docs(&a).find_view().sel,
        2,
        "the first row of the new page"
    );
    let row = mode_row(&mut a);
    assert!(row.contains("Docs 3 ") && !more_row(&mut a), "{row}");
    assert!(
        query::overlays(&a).has(overlays::Overlay::Find),
        "no file opens"
    );
    let _ = fs::remove_dir_all(&root);
}

// FIND-74: the search stops after the page, so no match after the stop shows, and a match by path
// after it waits for its page.
#[tokio::test]
async fn a_path_after_the_stop_waits_for_its_page() {
    let files = [
        ("a.md", "# A\n\nzebra\n"),
        ("b-zebra.md", "# B\n"),
        ("c.md", "# C\n\nzebra\n"),
    ];
    let (root, mut a) = paged("find-pages-stop", &files, 1);
    assert_eq!(listed(&a, &root), vec!["a.md"]);
    assert_eq!(
        searched(&a, &root),
        vec!["a.md"],
        "no match after the stop is sent"
    );
    open_last(&mut a);
    assert_eq!(
        listed(&a, &root),
        vec!["a.md", "b-zebra.md"],
        "the match by path in its page"
    );
    assert_eq!(
        searched(&a, &root),
        vec!["a.md"],
        "no match after the next stop is sent"
    );
    let _ = fs::remove_dir_all(&root);
}

// FIND-75: a new mode with less than a page before the stop makes the search go on until it has a
// page.
#[tokio::test]
async fn a_new_mode_in_dir_fills_its_page() {
    let files = [
        ("a.md", "# A\n\nzebra\n"),
        ("b.md", "# B\n\nzebra\n"),
        ("c.md", "# C\n\nzebra\n"),
        ("z/x.rs", "// zebra\n"),
        ("z/y.rs", "// zebra\n"),
        ("z/z.rs", "// zebra\n"),
    ];
    let (root, mut a) = paged("find-pages-mode", &files, 2);
    assert_eq!(searched(&a, &root), vec!["a.md", "b.md"], "a page of Docs");
    key(&mut a, KeyCode::Tab);
    assert_eq!(query::docs(&a).find_view().mode, FindMode::Code);
    a.settle_find();
    assert_eq!(
        listed(&a, &root),
        vec!["z/x.rs", "z/y.rs"],
        "a page of Code"
    );
    assert!(more_row(&mut a), "z/z.rs is not searched yet");
    let _ = fs::remove_dir_all(&root);
}

// FIND-76: when the search reaches the end with no new file, `+` and the last row go, and the
// selection stays on the last file.
#[tokio::test]
async fn the_end_removes_the_more_row() {
    let files = [
        ("a.md", "# A\n\nzebra\n"),
        ("b.md", "# B\n\nzebra\n"),
        ("c.md", "# C\n"),
    ];
    let (root, mut a) = paged("find-pages-end", &files, 2);
    assert!(more_row(&mut a) && mode_row(&mut a).contains("Docs 2+"));
    open_last(&mut a);
    assert_eq!(listed(&a, &root), vec!["a.md", "b.md"]);
    let row = mode_row(&mut a);
    assert!(row.contains("Docs 2 ") && !more_row(&mut a), "{row}");
    assert_eq!(query::docs(&a).find_view().sel, 1, "the last file");
    let _ = fs::remove_dir_all(&root);
}

// FIND-69: with an empty query the list has the recent files, the most recent first, whatever the
// order, with no `+` and no row that searches more. A regression guard: dir listed the recent files
// before the pages came.
#[tokio::test]
async fn an_empty_query_ignores_the_order() {
    let root = repo(
        "find-pages-empty",
        &[("a.md", "# A\n"), ("b.md", "# B\n"), ("c.md", "# C\n")],
    );
    fs::write(
        root.join("zendo-config.toml"),
        "[find]\nsort = \"dir\"\npage = 1\n",
    )
    .unwrap();
    let mut a = app(&root);
    for f in ["a.md", "b.md", "c.md"] {
        a.focus_on(Focus::Note);
        a.open_file(root.join(f));
        a.tick();
    }
    alt(&mut a, '/');
    a.settle_find();
    assert_eq!(
        listed(&a, &root),
        vec!["b.md", "a.md"],
        "the recent files without the open one"
    );
    assert!(
        !draw(&mut a, 140, 40)
            .iter()
            .any(|l| l.contains("to search more"))
    );
    let _ = fs::remove_dir_all(&root);
}
