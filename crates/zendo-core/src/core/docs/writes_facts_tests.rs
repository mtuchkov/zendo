//! The facts of the writes that the root and the runtime read, with no door into the model of the
//! writes (MODEL-2, COMP-2, PILLAR-4).
use crate::core::docs::held_texts;
use crate::core::docs::storage::{self, writes};
use crate::core::docs::{Cmd, Docs, Msg, Out};
use crate::core::shared::writes_io;
use crate::core::times;
use std::path::{Path, PathBuf};
use std::slice;

/// A write of `body` to `path` that the runtime has not answered.
fn write(d: &mut Docs, path: &Path, body: &str) {
    let msg = Msg::Write {
        path: path.to_path_buf(),
        body: body.into(),
        new: false,
    };
    d.update(msg, times::now());
}

/// The answer of the runtime to the first write of `path`: `result`, and the end of the request.
fn answer(d: &mut Docs, path: &Path, result: Result<&str, &str>) {
    let result = result.map(Into::into).map_err(String::from);
    let written = writes::News::Written {
        path: path.to_path_buf(),
        result,
    };
    d.update(
        Msg::Storage(storage::Msg::Writes(writes::Msg::News(written))),
        times::now(),
    );
    let ended = writes::News::Ended {
        path: path.to_path_buf(),
        done: 1,
    };
    d.update(
        Msg::Storage(storage::Msg::Writes(writes::Msg::News(ended))),
        times::now(),
    );
}

// WRITE-13, S76-36: while a write waits for the runtime, the group says that it runs and that it
// after its answer no write runs.
#[test]
fn the_group_says_which_writes_run() {
    let mut d = Docs::default();
    let path = PathBuf::from("/r/docs/notes/a.md");
    assert!(d.writes_none_run(), "no write yet");
    write(&mut d, &path, "mine\n");
    assert!(!d.writes_none_run());
    assert_eq!(d.writes_running(), slice::from_ref(&path));
    answer(&mut d, &path, Ok("mine\n"));
    assert!(d.writes_none_run(), "the write ended");
    assert!(d.writes_running().is_empty() && d.writes_failed().is_empty());
}

// WRITE-7, S76-12, S76-17: a write that failed is no write that runs; the group names its file and
// its text that is not saved, and no file that a write made again.
#[test]
fn the_group_names_the_failed_writes_and_their_texts() {
    let mut d = Docs::default();
    let path = PathBuf::from("/r/docs/notes/a.md");
    write(&mut d, &path, "mine\n");
    answer(&mut d, &path, Err("no room"));
    assert!(d.writes_none_run());
    assert_eq!(d.writes_failed(), slice::from_ref(&path));
    let again: Vec<(PathBuf, String)> = d
        .update(Msg::Quit, times::now())
        .into_iter()
        .filter_map(|out| match out {
            Out::Write(Cmd::Writes(writes_io::Cmd::Write { path, body, .. })) => {
                Some((path, body.to_string()))
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        again,
        [(path, "mine\n".to_string())],
        "the quit writes it again"
    );
    assert!(d.writes_again().is_empty());
}

// FILES-129: a text of zendo that waits for the choice of a version and that no file holds is
// unsaved text in its folder: its write neither runs nor failed, and it still keeps a delete of
// the folder.
#[test]
fn a_held_text_in_no_file_is_unsaved_in_its_folder() {
    let mut d = Docs::default();
    let path = PathBuf::from("/r/docs/x/a.md");
    held_texts::in_no_file(&mut d, &path);
    assert_eq!(d.unsaved_under(Path::new("/r/docs/x")), [path]);
}
