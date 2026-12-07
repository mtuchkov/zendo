//! The waiting writes alone (COMP-4).
use super::{AfterWrite, Base, Writes};
use std::path::Path;

const PATH: &str = "/r/docs/a.md";

fn path() -> &'static Path {
    Path::new(PATH)
}

#[test]
fn a_write_holds_the_text_that_the_file_has() {
    // WRITE-13: the base of the first write is the file as the model knows it; the base of the
    // next one is the text before it, which the runtime writes first.
    let mut writes = Writes::default();
    assert_eq!(writes.ask(path(), "one", Some("zero")), Base { text: Some("zero".into()), queued: false });
    assert_eq!(writes.ask(path(), "two", Some("zero")), Base { text: Some("one".into()), queued: true });
    assert_eq!(writes.written(path(), "one"), vec![], "one more write waits");
    assert_eq!(writes.written(path(), "two"), vec![]);
    assert!(writes.is_empty());
    assert_eq!(writes.ask(Path::new("/r/new.md"), "text", None), Base { text: None, queued: false }, "a new file has no base");
}

#[test]
fn a_change_from_outside_is_merged_and_not_written_over() {
    // WRITE-10, WRITE-12: the file got a line from outside; the text to write has both changes.
    let mut writes = Writes::default();
    writes.ask(path(), "a\nb mine\nc", Some("a\nb\nc"));
    let merged = writes.outside(path(), "a\nb\nc\nd outside").expect("a text to write");
    assert_eq!(merged, "a\nb mine\nc\nd outside");
    assert_eq!(writes.written(path(), &merged), vec![]);
    assert!(writes.is_empty());
}

#[test]
fn a_change_from_outside_is_merged_once() {
    // Two writes waited when the file changed: the runtime refuses both, and the second answer
    // tells nothing new. The merge has the text of the last request.
    let mut writes = Writes::default();
    writes.ask(path(), "a one", Some("a"));
    writes.ask(path(), "a one two", Some("a"));
    let merged = writes.outside(path(), "a\noutside").expect("a text to write");
    assert_eq!(merged, "a one two\noutside");
    assert_eq!(writes.outside(path(), "a\noutside"), None);
    assert_eq!(writes.outside(path(), "a\noutside\nagain").as_deref(), Some("a one two\noutside\nagain"), "a second change is new");
}

#[test]
fn a_step_goes_on_after_the_last_write() {
    // UNDO-12: the undo waits for the save before it, also when the save met a change.
    let mut writes = Writes::default();
    assert!(!writes.then(path(), AfterWrite::Undo), "no write waits: the caller goes on at once");
    writes.ask(path(), "mine", Some("base"));
    assert!(writes.then(path(), AfterWrite::Undo));
    let merged = writes.outside(path(), "base\noutside").expect("a text to write");
    assert_eq!(writes.written(path(), &merged), vec![AfterWrite::Undo]);
    writes.ask(path(), "x", Some("y"));
    writes.then(path(), AfterWrite::Redo);
    writes.failed(path());
    assert!(writes.is_empty(), "a failed write drops its steps");
}
