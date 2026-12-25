//! A file that the user opens from the file tree works like a note: read, write, and Claude.

use crate::common;
use common::{app, draw, key, repo, select_open_document, typ, until};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;
use zendo::core::app::query;
use zendo::core::app::{CHAT_KEY, Focus, Item, Mode};
use zendo::core::docs::editor::read;
use zendo::core::docs::tree;
use zendo::core::shared::read_place;
use zendo::keys::KeyCode;
use zendo::runtime::platform::Driver as App;

const DESIGN: &str = "docs/design.md";

// FILES-3: a file from the tree opens like a note; the user writes in it and asks Claude about it.
#[tokio::test]
async fn file_from_the_tree_works_like_a_note() {
    let root = repo(
        "tree-open-like-a-note",
        &[
            (DESIGN, "# Design\n\nThe first line of the design.\n"),
            ("docs/notes/.keep", ""),
        ],
    );
    let mut a = app(&root);
    a.toggle_tree();
    a.focus_on(Focus::Tree);
    draw(&mut a, 120, 30);
    a.tree(tree::Msg::Reveal(PathBuf::from(Path::new(DESIGN))));
    assert_eq!(
        query::docs(&a).tree_view().file.as_deref(),
        Some(Path::new(DESIGN)),
        "the row of the file"
    );
    key(&mut a, KeyCode::Enter);
    assert_eq!(
        query::docs(&a).library_view().current,
        Some(&root.join(DESIGN)),
        "the file opens"
    );

    the_user_writes_in_the_file(&mut a, &root);
    claude_answers_about_the_file(&mut a).await;
    let _ = fs::remove_dir_all(&root);
}

/// Write mode works on the open file `DESIGN` of `root`: the typed text goes to the disk.
fn the_user_writes_in_the_file(a: &mut App, root: &Path) {
    draw(a, 120, 30);
    let row = common::shown(a, read_place::Pass::Front)
        .text
        .iter()
        .position(|r| r.starts_with("The first"))
        .expect("read mode shows the file");
    a.reader(read::Msg::Place { row, col: 0 });
    key(a, KeyCode::Char('i'));
    assert_eq!(
        query::docs(a).writer().mode(),
        Mode::Write,
        "write mode works on the file"
    );
    typ(a, "Added ");
    // The pause of the autosave starts at the last typed key.
    a.pass(Duration::from_secs(2));
    assert!(
        fs::read_to_string(root.join(DESIGN))
            .unwrap()
            .contains("Added The first"),
        "the file on disk has the line"
    );
    key(a, KeyCode::Esc);
}

/// The user asks Claude about the open file, and the file goes with the question.
async fn claude_answers_about_the_file(a: &mut App) {
    a.open_panel();
    select_open_document(a);
    a.focus_on(Focus::Claude);
    typ(a, "what is in it");
    key(a, KeyCode::Enter);
    until(a, "the end of the turn with an answer", |a| {
        query::agent(a).threads().get(CHAT_KEY).is_some_and(|t| {
            t.busy.is_none() && t.items.iter().any(|i| matches!(i, Item::Agent(_)))
        })
    })
    .await;
    let items = &query::agent(a).threads()[CHAT_KEY].items;
    assert!(
        items
            .iter()
            .any(|i| matches!(i, Item::User(q) if q.contains("what is in it"))),
        "the chat shows the question"
    );
    let answer: String = items
        .iter()
        .filter_map(|i| {
            if let Item::Agent(s) = i {
                Some(s.as_str())
            } else {
                None
            }
        })
        .collect();
    assert!(
        answer.contains("file link") && answer.contains("design.md"),
        "the file goes with the question: {answer}"
    );
}
