//! Find: sort (docs/zendo/find-sort.md) and pages (docs/zendo/find-pages.md): the order of the list
//! and its limits. The search in the text runs on a worker: `settle_find` waits for it.

mod common;
use common::*;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::path::Path;
use zendo::core::app::Focus;
use zendo::runtime::Driver as App;

fn alt(a: &mut App, c: char) {
    a.on_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::ALT));
}

/// Open a file as the user does, and let zendo see it.
fn open(a: &mut App, root: &Path, rel: &str) {
    a.focus_on(Focus::Note);
    a.open_file(root.join(rel));
    a.tick();
}

/// The paths of the list, relative to the repository.
fn listed(a: &App, root: &Path) -> Vec<String> {
    a.docs.files().find().items().iter().map(|i| i.path.strip_prefix(root).unwrap().display().to_string()).collect()
}

// FIND-61: rank cuts the matches by path of a mode after the sort, so a recent file whose path
// sorts after the limit still comes first, and the mode shows no more rows than the limit.
#[tokio::test]
async fn a_recent_file_is_not_cut_before_the_sort() {
    let names: Vec<String> = (0..60).map(|i| format!("docs/a{i:02}.md")).chain(["docs/z.md".to_string()]).collect();
    let files: Vec<(&str, &str)> = names.iter().map(|n| (n.as_str(), "# A file\n")).collect();
    let root = repo("find-sort-cut", &files);
    let mut a = app(&root);
    open(&mut a, &root, "docs/z.md");
    open(&mut a, &root, "docs/a59.md");
    alt(&mut a, '/');
    typ(&mut a, "md");
    a.settle_find();
    let list = listed(&a, &root);
    assert_eq!(list.get(..2), Some(&["docs/a59.md".to_string(), "docs/z.md".to_string()][..]), "the recent files first, also after the limit of the paths");
    let rest: Vec<String> = (0..48).map(|i| format!("docs/a{i:02}.md")).collect();
    assert_eq!(list.get(2..), Some(&rest[..]), "then by path, and the limit of the matches by path cuts the rest");
    let _ = std::fs::remove_dir_all(&root);
}

// FIND-61: in Code mode a file that is not text takes no place of the limit, also when its path
// sorts first.
#[tokio::test]
async fn a_file_that_is_not_text_takes_no_place_of_the_limit() {
    let names: Vec<String> = (0..51).map(|i| format!("src/c{i:02}.rs")).collect();
    let mut files: Vec<(&str, &str)> = names.iter().map(|n| (n.as_str(), "fn main() {}\n")).collect();
    files.push(("src/a.bin", "\0\0binary\0"));
    let root = repo("find-sort-binary", &files);
    let mut a = app(&root);
    alt(&mut a, '/');
    a.on_key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
    typ(&mut a, "src");
    a.settle_find();
    let want: Vec<String> = (0..50).map(|i| format!("src/c{i:02}.rs")).collect();
    assert_eq!(listed(&a, &root), want, "the binary file is no row and takes no place");
    let _ = std::fs::remove_dir_all(&root);
}

// FIND-61, FIND-67: only the files within the limit ask the runtime for their title, so a query that
// matches many code files reads no more of them than the limit.
#[tokio::test]
async fn only_the_files_within_the_limit_ask_for_their_title() {
    let names: Vec<String> = (0..120).map(|i| format!("src/c{i:03}.rs")).collect();
    let files: Vec<(&str, &str)> = names.iter().map(|n| (n.as_str(), "fn main() {}\n")).collect();
    let root = repo("find-sort-asked", &files);
    let mut a = app(&root);
    alt(&mut a, '/');
    a.on_key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
    typ(&mut a, "src");
    a.settle_find();
    assert_eq!(listed(&a, &root).len(), 50);
    let asked: Vec<String> = a.docs.files().find().asked().iter().map(|p| p.strip_prefix(&root).unwrap().display().to_string()).collect();
    let want: Vec<String> = (0..50).map(|i| format!("src/c{i:03}.rs")).collect();
    assert_eq!(asked, want, "the files within the limit ask, and no file after it");
    let _ = std::fs::remove_dir_all(&root);
}
