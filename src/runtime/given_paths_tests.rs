use super::Given;
use crate::runtime::test_folder;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

/// A folder with a real folder `real/notes` and a link `link` to `real`.
fn linked(name: &str) -> (PathBuf, PathBuf) {
    let base = test_folder::own(test_folder::temp(&format!("zendo-given-{name}")));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(base.join("real/notes")).unwrap();
    symlink(base.join("real"), base.join("link")).unwrap();
    (base.join("link"), base.join("real").canonicalize().unwrap())
}

// FILES-101, WRITE-16 (#214): the event path of a folder that the user gave through a link, in the
// real form that FSEvents tells, belongs to the folder: it comes back in the form given.
#[test]
fn a_real_event_path_comes_back_in_the_given_form() {
    let (link, real) = linked("real");
    let given = Given::default();
    given.note(&link.join("notes"));
    assert_eq!(given.of(&real.join("notes")), link.join("notes"));
    assert_eq!(given.of(&real.join("notes/a.md")), link.join("notes/a.md"));
}

// FILES-101: a path in the given form, or of no linked folder, stays as it is (Linux).
#[test]
fn other_paths_stay_as_they_are() {
    let (link, real) = linked("stay");
    let given = Given::default();
    given.note(&link.join("notes"));
    assert_eq!(given.of(&link.join("notes/a.md")), link.join("notes/a.md"));
    assert_eq!(given.of(&real.join("other")), real.join("other"));
    let plain = Given::default();
    plain.note(&real.join("notes"));
    assert_eq!(plain.of(&real.join("notes/a.md")), real.join("notes/a.md"));
}
