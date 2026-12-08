use super::*;

// NOTESREP-3: a note that waits keeps its path as it is (a space, a newline) and the text that it
// had; no note that waits leaves no file.
#[test]
fn the_notes_that_wait_keep_their_names() {
    let base = crate::runtime::test_folder::temp("zendo-sync-waiting");
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(base.join("zendo")).unwrap();
    let stage = Stage { repo: base.clone(), home: base.join("zendo") };
    let wait = |path: &str| Change { old_mode: "100644".into(), old: "ab".into(), new_mode: String::new(), new: String::new(), path: path.into() };
    let left = [wait("a/~/x y.md"), wait("a/~/new\nline.md")];
    stage.keep(left.iter()).unwrap();
    assert_eq!(stage.waiting(), left);
    stage.keep(std::iter::empty()).unwrap();
    assert!(stage.waiting().is_empty() && !base.join("zendo/waiting").exists());
    let _ = std::fs::remove_dir_all(&base);
}
