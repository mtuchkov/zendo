//! The lexical form of a path, with no look at the disk.
use super::lexical;
use std::path::{Path, PathBuf};

// TABS-6, TABS-21: a path loses its `.` and each `name/..`; `..` of the root is the root, and a
// `..` with no name before it stays.
#[test]
fn a_lexical_path_has_no_dot_dot_after_a_name() {
    assert_eq!(lexical(Path::new("/../a/./b/../c")), PathBuf::from("/a/c"));
    assert_eq!(lexical(Path::new("../a/../../b")), PathBuf::from("../../b"));
}
