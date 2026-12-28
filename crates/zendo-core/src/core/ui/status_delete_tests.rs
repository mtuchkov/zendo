//! The words of the questions of the delete of a folder (FILES-127, FILES-133).
use super::{ask, keys};
use crate::core::shared::FolderCount;
use std::time::Duration;
use zendo_test_support::testing;

// FILES-127: the second question names the folder, its files and folders, and the files that
// the tree does not show; while the runtime counts, it says so.
#[test]
fn the_second_question_names_the_count() {
    let count = |files, folders, hidden| FolderCount {
        files,
        folders,
        hidden,
        print: 0,
    };
    assert_eq!(
        ask("zendo", Some(&count(12, 3, 4))),
        (
            "DELETE ALL",
            "zendo/ holds 12 files and 3 folders, 4 not shown in the tree: delete all? ".into()
        )
    );
    assert_eq!(
        ask("zendo", Some(&count(1, 0, 0))).1,
        "zendo/ holds 1 file: delete all? "
    );
    assert_eq!(
        ask("zendo", Some(&count(0, 1, 0))).1,
        "zendo/ holds 0 files and 1 folder: delete all? "
    );
    assert_eq!(
        ask("zendo", None),
        ("DELETE", "counting what zendo/ holds… ".into())
    );
}

// FILES-133: the key of yes shows only when it counts; no shows at once.
#[test]
fn the_key_of_yes_shows_at_its_time() {
    let now = testing::now();
    let ready = now + Duration::from_millis(700);
    assert_eq!(keys("y", Some(ready), now), "n");
    assert_eq!(keys("y", None, now), "n");
    assert_eq!(keys("y", Some(ready), ready), "y / n");
}
