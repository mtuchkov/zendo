//! The undo of the file actions of the tree and the trash of zendo, through keys and a test
//! terminal (docs/zendo/files/files-undo.md).
use crate::common;
use common::{app, ctrl, draw, key, repo};
use std::fs;
use std::path::{Path, PathBuf};
use zendo::core::app::{Config, Focus, query};
use zendo::core::docs;
use zendo::core::shared::Keep;
use zendo::core::shared::file_prompt::FilePrompt;
use zendo::core::shared::notes_repo::NotesRepo;
use zendo::keys::KeyCode;
use zendo::runtime::Driver;
use zendo_test_support::test_folder;

const FILE: &str = "docs/zendo/notes.md";

fn files() -> Vec<(&'static str, &'static str)> {
    vec![("docs/zendo/zendo.md", "# Zendo\n"), (FILE, "# Notes\n")]
}

/// An app with the file tree open and in focus, every folder open, and the row of `rel` selected.
fn in_tree(root: &Path, rel: &str) -> Driver {
    let mut a = app(root);
    a.toggle_tree();
    draw(&mut a, 140, 30);
    a.focus_on(Focus::Tree);
    a.tree(docs::Msg::tree_expand_all());
    let at = query::docs(&a)
        .tree_view()
        .rows
        .iter()
        .position(|r| r.rel.ends_with(rel))
        .unwrap_or_else(|| panic!("{rel} in the tree"));
    a.tree(docs::Msg::tree_select_row(at));
    a
}

/// The last row of the screen: the line of the status bar.
fn status_line(a: &mut Driver) -> String {
    draw(a, 140, 30)[29].clone()
}

fn flash(a: &Driver) -> String {
    query::status(a).view().said.unwrap_or_default()
}

/// The files in the trash of `root`, at any depth.
fn in_trash(root: &Path) -> Vec<PathBuf> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = entry.path();
            match path.is_dir() {
                true => walk(&path, out),
                false => out.push(path),
            }
        }
    }
    let mut out = Vec::new();
    walk(&root.join(".zendo/trash"), &mut out);
    // The `.gitignore` of the trash keeps git away from it (FILES-149): no item of the user.
    out.retain(|path| *path != root.join(".zendo/trash/.gitignore"));
    out
}

/// `delete` and `y` on the file `FILE` of the tree: the question waits for the trash first.
fn deleted(root: &Path) -> Driver {
    let mut a = in_tree(root, "zendo/notes.md");
    key(&mut a, KeyCode::Delete);
    let asks = FilePrompt::Delete {
        rel: FILE.into(),
        keep: Some(Keep::Trash),
    };
    assert_eq!(query::docs(&a).library_view().prompt.cloned(), Some(asks));
    let line = status_line(&mut a);
    assert!(line.contains("delete notes.md? y / n"), "{line}");
    key(&mut a, KeyCode::Char('y'));
    assert!(!root.join(FILE).exists(), "the file is gone");
    a
}

// FILES-135, FILES-136, FILES-137, FILES-143: a delete moves the file into `.zendo/trash`, which
// the tree does not show; `tree.undo` asks `restore notes.md? y / n`, and `y` brings the file back
// with its text and leaves no item in the trash.
#[test]
fn a_deleted_file_comes_back() {
    let root = repo("undo-back", &files());
    let mut a = deleted(&root);
    let trashed = in_trash(&root);
    assert_eq!(trashed.len(), 1, "{trashed:?}");
    assert!(trashed[0].ends_with(FILE), "{trashed:?}");
    assert_eq!(fs::read_to_string(&trashed[0]).unwrap(), "# Notes\n");
    let rows = &query::docs(&a).tree_view().rows;
    assert!(
        !rows.iter().any(|r| r.rel.starts_with(".zendo")),
        "the tree does not show the trash"
    );
    ctrl(&mut a, 'z');
    let line = status_line(&mut a);
    assert!(
        line.contains("UNDO") && line.contains("restore notes.md? y / n"),
        "{line}"
    );
    key(&mut a, KeyCode::Char('y'));
    assert_eq!(fs::read_to_string(root.join(FILE)).unwrap(), "# Notes\n");
    assert!(in_trash(&root).is_empty(), "the trash holds no item");
    assert!(flash(&a).contains("restored"), "{}", flash(&a));
    ctrl(&mut a, 'z');
    assert_eq!(flash(&a), "nothing to undo");
    let _ = fs::remove_dir_all(&root);
}

// FILES-138: a new file at the place of a deleted one: the undo changes no file and says why.
#[test]
fn an_undo_into_a_taken_place_changes_nothing() {
    let root = repo("undo-taken", &files());
    let mut a = deleted(&root);
    fs::write(root.join(FILE), "# New\n").unwrap();
    ctrl(&mut a, 'z');
    key(&mut a, KeyCode::Char('y'));
    assert_eq!(fs::read_to_string(root.join(FILE)).unwrap(), "# New\n");
    let trashed = in_trash(&root);
    assert_eq!(fs::read_to_string(&trashed[0]).unwrap(), "# Notes\n");
    assert!(flash(&a).contains("notes.md is there"), "{}", flash(&a));
    let _ = fs::remove_dir_all(&root);
}

// FILES-136: a delete stays in the history over a restart while the trash holds its file.
#[test]
fn a_delete_comes_back_after_a_restart() {
    let root = repo("undo-restart", &files());
    drop(deleted(&root));
    // The new run starts with the tree closed, as a first run does.
    let _ = fs::remove_file(root.join(".zendo/db.json"));
    let mut a = in_tree(&root, "zendo/zendo.md");
    ctrl(&mut a, 'z');
    let line = status_line(&mut a);
    assert!(line.contains("restore notes.md? y / n"), "{line}");
    key(&mut a, KeyCode::Char('y'));
    assert_eq!(fs::read_to_string(root.join(FILE)).unwrap(), "# Notes\n");
    let _ = fs::remove_dir_all(&root);
}

// FILES-139, FILES-140: a note of the notes repo outside the trusted folder: the question says that
// its delete cannot be undone, and after `y` the note is gone and the trash holds nothing.
#[test]
fn an_item_outside_the_trust_is_named_before_the_answer() {
    let root = repo("undo-outside", &files());
    let notes = test_folder::temp("undo-outside-notes");
    fs::create_dir_all(&notes).unwrap();
    fs::write(notes.join("2026-11-13-b.md"), "# B\n").unwrap();
    let config = Config {
        notes_dir: notes.clone(),
        notes_repo: Some(NotesRepo {
            path: notes.clone(),
            machine: "m".into(),
            sync_seconds: 15,
        }),
        ..common::config(&root)
    };
    let mut a = Driver::new(config).unwrap();
    a.toggle_tree();
    draw(&mut a, 140, 30);
    a.focus_on(Focus::Tree);
    a.tree(docs::Msg::tree_expand_all());
    let at = query::docs(&a)
        .tree_view()
        .rows
        .iter()
        .position(|r| r.rel.ends_with("2026-11-13-b.md"))
        .expect("the note in the tree");
    a.tree(docs::Msg::tree_select_row(at));
    key(&mut a, KeyCode::Delete);
    let line = status_line(&mut a);
    let said = "delete 2026-11-13-b.md? it is outside the folder you trusted: this delete cannot \
                be undone. y / n";
    assert!(line.contains(said), "{line}");
    key(&mut a, KeyCode::Char('y'));
    assert!(!notes.join("2026-11-13-b.md").exists(), "the note is gone");
    assert!(in_trash(&root).is_empty(), "the trash holds nothing");
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&notes);
}

// FILES-136: the history belongs to the workspace, not to a view: after a delete, the filter, a
// closed folder and another view of the tree, `tree.undo` still asks about the deleted file and
// brings it back.
#[test]
fn the_undo_does_not_depend_on_the_view() {
    let root = repo("undo-view", &files());
    let mut a = deleted(&root);
    key(&mut a, KeyCode::Char('`'));
    common::typ(&mut a, "zendo");
    key(&mut a, KeyCode::Esc);
    key(&mut a, KeyCode::Char('_'));
    key(&mut a, KeyCode::Char('v'));
    a.focus_on(Focus::Tree);
    ctrl(&mut a, 'z');
    let line = status_line(&mut a);
    assert!(line.contains("restore notes.md? y / n"), "{line}");
    key(&mut a, KeyCode::Char('y'));
    assert_eq!(fs::read_to_string(root.join(FILE)).unwrap(), "# Notes\n");
    let _ = fs::remove_dir_all(&root);
}
