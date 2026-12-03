//! The failure of a command that panics, for each kind of answer.
use super::*;

fn panics(_: Cmd, _: &Context) -> Vec<Msg> {
    panic!("a defect in a command");
}

fn failed(command: Cmd) -> Vec<Msg> {
    guarded(panics, command, &Context::default())
}

// COMMAND-2, FAIL-1, FAIL-2: a write that panics answers as a write that failed: the core shows
// the failure and keeps the text as not saved.
#[test]
fn a_write_that_panics_answers_with_its_failure() {
    let note = failed(Cmd::WriteNote { path: "/r/a.md".into(), body: "text".into(), base: None, new: false });
    assert!(matches!(&note[..], [Msg::NoteWritten { path, result: Err(error) }] if path.ends_with("a.md") && error.contains("a defect in a command")), "{note:?}");
    let state = failed(Cmd::Write { file: Own::State, text: "{}".into() });
    assert!(matches!(&state[..], [Msg::Wrote { file: Own::State, failure: Some(error) }] if error.contains("a defect in zendo")), "{state:?}");
    let file = failed(Cmd::File(FileOp::Delete { path: "/r/a.md".into() }));
    assert!(matches!(&file[..], [Msg::FileDone { op: FileOp::Delete { .. }, result: Err(Refusal::Failed(_)) }]), "{file:?}");
}

// COMMAND-2, FAIL-1: an answer that holds no failure ends the wait of the core, and the failure
// comes beside it; a command with no answer tells its failure alone. The name is the kind of the
// command, with none of its data.
#[test]
fn a_read_that_panics_ends_the_wait_and_tells_the_failure() {
    let wrap = crate::core::app::Wrap::Prose(80);
    let open = failed(Cmd::OpenDocument { ticket: 7, path: "/r/a.md".into(), text: Some("a secret text".into()), wrap, visible: crate::core::app::Visible { line: 0, lead: 0, height: 10 } });
    assert!(matches!(&open[..], [Msg::DocumentOpened { ticket: 7, kept: None, read: None, .. }, Msg::CommandFailed { command, error }] if command == "OpenDocument" && error.contains("a defect in a command")), "{open:?}");
    let tips = failed(Cmd::LoadTips { config: Default::default(), profile: None });
    assert!(matches!(&tips[..], [Msg::CommandFailed { command, .. }] if command == "LoadTips"), "{tips:?}");
    assert_eq!(name_of(&Cmd::Ring), "Ring");
}

// A command that does not panic gives its messages as they are.
#[test]
fn a_command_that_ends_gives_its_messages() {
    fn tells(_: Cmd, _: &Context) -> Vec<Msg> {
        vec![Msg::Tick]
    }
    assert!(matches!(&guarded(tells, Cmd::Ring, &Context::default())[..], [Msg::Tick]));
}
