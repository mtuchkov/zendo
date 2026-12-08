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
    // The texts of files end with a new line (S74-29).
    writes.ask(path(), "a\nb mine\nc\n", Some("a\nb\nc\n"));
    let merged = writes.outside(path(), "a\nb\nc\nd outside\n").expect("a text to write").expect("a merge");
    assert_eq!(merged, "a\nb mine\nc\nd outside\n");
    assert_eq!(writes.written(path(), &merged), vec![]);
    assert!(writes.is_empty());
}

#[test]
fn a_change_from_outside_is_merged_once() {
    // Two writes waited when the file changed: the runtime refuses both, and the second answer
    // tells nothing new. The merge has the text of the last request.
    let mut writes = Writes::default();
    writes.ask(path(), "a one\n\nb", Some("a\n\nb"));
    writes.ask(path(), "a one two\n\nb", Some("a\n\nb"));
    let merged = writes.outside(path(), "a\n\nb\noutside").expect("a text to write").expect("a merge");
    assert_eq!(merged, "a one two\n\nb\noutside");
    assert_eq!(writes.outside(path(), "a\n\nb\noutside"), None);
    assert_eq!(writes.outside(path(), "a\n\nb\noutside\nagain").and_then(Result::ok).as_deref(), Some("a one two\n\nb\noutside\nagain"), "a second change is new");
}

#[test]
fn a_step_goes_on_after_the_last_write() {
    // UNDO-12: the undo waits for the save before it, also when the save met a change.
    let mut writes = Writes::default();
    assert!(!writes.then(path(), AfterWrite::Undo), "no write waits: the caller goes on at once");
    writes.ask(path(), "mine\n\nend", Some("base\n\nend"));
    assert!(writes.then(path(), AfterWrite::Undo));
    let merged = writes.outside(path(), "base\n\nend\noutside").expect("a text to write").expect("a merge");
    assert_eq!(writes.written(path(), &merged), vec![AfterWrite::Undo]);
    writes.ask(path(), "x", Some("y"));
    writes.then(path(), AfterWrite::Redo);
    writes.failed(path());
    assert!(writes.none_runs(), "a failed write drops its steps");
    assert!(!writes.then(path(), AfterWrite::Undo), "S76-14: no write runs after a failure: the step goes at once");
    assert_eq!(writes.unsaved().map(|(_, text)| text.as_str()).collect::<Vec<_>>(), ["x"], "the failed text waits for one more try");
}

#[test]
fn a_change_that_meets_the_text_that_waits_is_no_merge() {
    // WRITE-18: the file changed the line that the text of zendo changed: no merge, and the text
    // of zendo stays for the backup.
    let mut writes = Writes::default();
    writes.ask(path(), "a\nb mine\nc", Some("a\nb\nc"));
    assert_eq!(writes.update(super::writes_msg::Msg::Outside { path: path().into(), disk: "a\nb theirs\nc".into() }), vec![super::writes_msg::Out::Meets("a\nb mine\nc".into())]);
    assert!(writes.waits(path()), "the text of zendo still waits");
}

#[test]
fn a_held_write_waits_for_the_choice() {
    // WRITE-26: while a backup waits, a write asks nothing of the runtime; after the choice of
    // the text of zendo, the last text goes on the chosen file; after the choice of the file, it
    // goes.
    use super::writes_msg::{Msg, Out};
    let mut writes = Writes::default();
    writes.update(Msg::Hold { path: path().into(), text: Some("mine\n".into()), disk: Some("theirs\n".into()) });
    let outs = writes.update(Msg::Ask { path: path().into(), text: "mine more\n".into(), known: Some("theirs\n".into()) });
    assert!(outs.contains(&Out::Held), "{outs:?}");
    let outs = writes.update(Msg::Release { path: path().into(), disk: Some("mine\n".into()), write: true, text: None });
    assert_eq!(outs, vec![Out::Again { body: "mine more\n".into(), base: Some("mine\n".into()) }]);
    assert!(writes.waits(path()), "the write goes as a new request");
    let outs = writes.update(Msg::Ask { path: path().into(), text: "next\n".into(), known: None });
    assert!(!outs.contains(&Out::Held), "no backup waits any more");
    writes.update(Msg::Hold { path: path().into(), text: None, disk: None });
    assert!(writes.update(Msg::Release { path: path().into(), disk: Some("theirs\n".into()), write: false, text: None }).is_empty());
    assert!(writes.is_empty(), "the choice of the file drops the text of zendo");
}

#[test]
fn a_write_that_waits_for_a_choice_holds_no_exit() {
    // WRITE-7 (S74-20): the exit waits for the writes that the runtime answers, not for one that
    // waits for the choice of a version.
    use super::writes_msg::Msg;
    let mut writes = Writes::default();
    writes.update(Msg::Hold { path: path().into(), text: Some("mine\n".into()), disk: Some("theirs\n".into()) });
    assert!(writes.none_runs());
    writes.ask(Path::new("/r/docs/b.md"), "b", None);
    assert!(!writes.none_runs());
}

#[test]
fn the_stop_of_a_text_in_no_file_is_for_its_document() {
    // WRITE-7 (S74-27): the quit stayed for the text of zendo of `a.md`, which no file holds. A
    // write of another document that fails at the next quit stops the exit too, and a write of
    // another document that ends keeps the stop of `a.md`.
    let mut writes = Writes::default();
    writes.ask(path(), "mine", Some("base"));
    writes.stop_exit(path().to_path_buf());
    let (b, c) = (Path::new("/r/docs/b.md"), Path::new("/r/docs/c.md"));
    writes.ask(b, "b text", None);
    writes.ask(c, "c text", None);
    assert!(!writes.stopped_for(b), "a failed write of b.md keeps zendo open");
    writes.written(c, "c text");
    assert!(writes.stopped_for(path()), "the write of c.md clears no stop of a.md");
}
