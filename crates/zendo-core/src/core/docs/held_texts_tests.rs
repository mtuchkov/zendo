//! The texts of zendo that wait for the choice of a version, for the unit tests of the docs group
//! (S74-20): the backups and the quit use them.
use super::storage::{self, writes};
use super::{Docs, Msg};
use crate::core::times;
use std::path::Path;

/// The text "mine" of `path` waits for the choice of a version, and no file holds it (S74-20).
pub(super) fn in_no_file(d: &mut Docs, path: &Path) {
    let write = Msg::Write {
        path: path.to_path_buf(),
        body: "mine\n".into(),
        new: false,
    };
    d.update(write, times::now());
    let hold = writes::Msg::Hold {
        path: path.to_path_buf(),
        text: None,
        disk: None,
    };
    d.update(Msg::Storage(storage::Msg::Writes(hold)), times::now());
    assert_eq!(d.texts_in_no_file(), [path], "the text is in no file");
}
