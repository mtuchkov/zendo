//! The names of the folders of the trash (FILES-137, FILES-144).
use super::{trash_depth, trash_secs, trash_slot};
use std::path::Path;

// FILES-137, FILES-144: the name of a folder of the trash gives its time and the depth of the path
// of its item in it, for a file of the repository and for a file outside it.
#[test]
fn a_folder_of_the_trash_names_its_time_and_depth() {
    let root = Path::new("/repo");
    let (name, rel) = trash_slot(root, Path::new("/repo/docs/a.md"), (1_800_000_000, 3));
    assert_eq!(name, "1800000000-3-2");
    assert_eq!(rel, Path::new("docs/a.md"));
    assert_eq!(trash_depth(&name), Some(2));
    assert_eq!(trash_secs(&name), Some(1_800_000_000));
    let (name, rel) = trash_slot(root, Path::new("/notes/b.md"), (5, 1));
    assert_eq!(
        (name.as_str(), rel.as_path()),
        ("5-1-r2", Path::new("notes/b.md"))
    );
    assert_eq!(trash_depth(&name), Some(2));
}

// FILES-144: a folder of another form has no time and no depth: the cleaning leaves it.
#[test]
fn a_folder_of_another_form_has_no_time() {
    assert_eq!(trash_depth("old"), None);
    assert_eq!(trash_secs("old"), None);
    assert_eq!(trash_depth("5-1-x"), None);
}
