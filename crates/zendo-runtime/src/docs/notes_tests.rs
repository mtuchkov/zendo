use super::{load_all, path_for};
use std::{env, fs};
use zendo_test_support::test_folder;

#[test]
fn a_missing_notes_folder_is_not_created_on_load() {
    let root = test_folder::own(
        env::temp_dir().join(format!("zendo-notes-missing-{}", test_folder::tag())),
    );
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    let dir = root.join("docs/notes");
    assert!(load_all(&dir, &root.join(".locks")).unwrap().is_empty());
    assert!(!root.join("docs/notes").exists());
    let first = path_for(&dir, "First", chrono::Local::now().date_naive());
    fs::create_dir_all(first.parent().unwrap()).unwrap();
    fs::write(&first, "# First\n").unwrap();
    assert_eq!(load_all(&dir, &root.join(".locks")).unwrap().len(), 1);
}
