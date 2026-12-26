use super::Given;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use zendo_test_support::test_folder;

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

// FILES-101 (#214): a path in the form of a watched folder stays, also when another watched folder
// is its link (Linux: the link and the real folder of an open document are both watched).
#[test]
fn a_path_of_a_watched_form_is_not_rewritten() {
    let (link, real) = linked("both");
    let given = Given::default();
    given.note(&link.join("notes"));
    given.note(&real.join("notes"));
    assert_eq!(given.of(&real.join("notes/a.md")), real.join("notes/a.md"));
    assert_eq!(given.of(&link.join("notes/a.md")), link.join("notes/a.md"));
}

// FILES-101: a folder that is not watched any more, and a pair that a new link replaced, map no more.
#[test]
fn a_pair_ends_with_its_folder_and_is_replaced_by_the_same_given_path() {
    let (link, real) = linked("stale");
    let given = Given::default();
    given.note(&link.join("notes"));
    given.forget(&link.join("notes"));
    assert_eq!(
        given.of(&real.join("notes/a.md")),
        real.join("notes/a.md"),
        "a forgotten folder"
    );
    let base = link.parent().unwrap().to_path_buf();
    fs::create_dir_all(base.join("other/notes")).unwrap();
    given.note(&link.join("notes"));
    fs::remove_file(&link).unwrap();
    symlink(base.join("other"), &link).unwrap();
    given.note(&link.join("notes"));
    let other = base.join("other").canonicalize().unwrap();
    assert_eq!(given.of(&other.join("notes/a.md")), link.join("notes/a.md"));
    assert_eq!(
        given.of(&real.join("notes/a.md")),
        real.join("notes/a.md"),
        "the old pair is gone"
    );
    given.clear();
    assert_eq!(
        given.of(&other.join("notes/a.md")),
        other.join("notes/a.md"),
        "no root, no change"
    );
}

// FILES-101: of nested links the longest real path wins; of two roots with one real path the first
// noted; a relative path and one with `..` are no path of a root.
#[test]
fn the_longest_real_path_wins_and_odd_paths_stay() {
    let (link, real) = linked("nested");
    let base = link.parent().unwrap().to_path_buf();
    symlink(real.join("notes"), base.join("inner")).unwrap();
    let given = Given::default();
    given.note(&link);
    given.note(&base.join("inner"));
    assert_eq!(given.of(&real.join("notes/a.md")), base.join("inner/a.md"));
    assert_eq!(given.of(&real.join("x")), link.join("x"));
    symlink(&real, base.join("twin")).unwrap();
    given.note(&base.join("twin"));
    assert_eq!(
        given.of(&real.join("y")),
        link.join("y"),
        "the first of two with one real path"
    );
    assert_eq!(
        given.of(Path::new("notes/a.md")),
        PathBuf::from("notes/a.md")
    );
    let dotted = real.join("notes/../x");
    assert_eq!(given.of(&dotted), dotted);
}
