//! The view of the file tree at the start (FILES-66): the structure view, whatever view the user
//! left at the last quit.

use crate::common;
use common::{app, key, repo};
use ratatui::crossterm::event::KeyCode;
use std::fs;
use zendo::core::app::query;
use zendo::core::shared::tree::View;

const STRUCTURE: &str = "[[entry]]\npath = \"docs\"\nlabel = \"Docs\"\nmain = true\n";

// FILES-66
#[tokio::test]
async fn the_tree_starts_in_the_structure_view() {
    let root = repo(
        "tree-start",
        &[
            ("project-structure.toml", STRUCTURE),
            ("docs/a.md", "# a\n"),
            ("src/b.rs", "fn b() {}\n"),
        ],
    );
    let mut a = app(&root);
    a.toggle_tree();
    assert_eq!(
        query::docs(&a).tree_view().view,
        View::Structure,
        "the default view"
    );
    key(&mut a, KeyCode::Char('v'));
    key(&mut a, KeyCode::Char('v'));
    assert_eq!(query::docs(&a).tree_view().view, View::Text);
    a.stop_all();
    drop(a);
    let mut a = app(&root);
    assert_eq!(
        query::docs(&a).tree_view().view,
        View::Structure,
        "the next start shows the structure view again"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}

// FILES-66
#[tokio::test]
async fn without_main_materials_the_tree_starts_in_the_docs_view() {
    let root = repo("tree-start-docs", &[("docs/a.md", "# a\n")]);
    let mut a = app(&root);
    a.toggle_tree();
    key(&mut a, KeyCode::Char('v'));
    assert_ne!(query::docs(&a).tree_view().view, View::Docs);
    a.stop_all();
    drop(a);
    let mut a = app(&root);
    assert_eq!(
        query::docs(&a).tree_view().view,
        View::Docs,
        "no structure: the docs view"
    );
    a.stop_all();
    let _ = fs::remove_dir_all(&root);
}
