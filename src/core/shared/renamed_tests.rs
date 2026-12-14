//! A path after a rename, alone.
use super::renamed;

// TABS-14, B4B-223: the file that moves, and each file of a folder that moves, take the new name;
// a path that only starts with the same letters stays.
#[test]
fn a_path_follows_the_rename_of_its_file_or_folder() {
    assert_eq!(renamed("a.md", "a.md", "b.md"), "b.md");
    assert_eq!(renamed("f/a.md", "f", "g"), "g/a.md");
    assert_eq!(renamed("fa/a.md", "f", "g"), "fa/a.md");
    assert_eq!(renamed("c.md", "a.md", "b.md"), "c.md");
}
