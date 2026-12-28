//! The gate of the commands for the agent alone, over a writer of the documents that the test
//! holds.
use super::AgentGate;
use crate::core::app::{Cmd, Own};
use crate::core::shared::agent;
use crate::core::shared::own_text::OwnText;
use crate::runtime::Router;
use crate::runtime::perform::keys;
use crate::runtime::platform::gate::{Gate, Let};
use crate::runtime::platform::writer::Writer;
use crate::runtime::sink::Sink;
use std::path::Path;
use std::sync::Arc;
use tokio::sync::Notify;
use tokio::sync::mpsc::unbounded_channel;

/// The gate over a writer that does no write, and the writer.
fn gate() -> (AgentGate<Router>, Writer<Router>) {
    let (results, _answers) = unbounded_channel();
    let writer = Writer::start(
        Arc::new(|_| Vec::new()),
        Box::new(Sink::new(&results)),
        keys::WRITES,
    );
    (
        AgentGate::new(writer.clone(), Arc::new(Notify::new())),
        writer,
    )
}

/// A question of the thread `key` that reads the note `/notes/a.md`.
fn prompt(key: &str) -> Cmd {
    Cmd::agent(agent::Cmd::Prompt {
        key: key.into(),
        known: None,
        text: "a question".into(),
        attach: Vec::new(),
        reads: vec!["/notes/a.md".into()],
        instructions: None,
    })
}

// COMMAND-7: the router gives the gate the commands for the agent; each other command does not
// wait there.
#[test]
fn the_gate_takes_only_the_commands_for_the_agent() {
    let write = Cmd::Write {
        file: Own::State,
        text: OwnText::Made(String::new()),
    };
    assert!(!keys::to_gate(&write));
    assert!(keys::to_gate(&prompt("k")));
}

// COMMAND-7, S72-4: a question whose note has no write that waits goes at once.
#[test]
fn a_question_with_no_write_that_waits_goes_at_once() {
    let (mut gate, _writer) = gate();
    let lets = gate.hold(prompt("k"));
    assert!(
        matches!(lets.as_slice(), [Let::Go(Cmd::Agent(_))]),
        "{lets:?}"
    );
}

// S72-3: a Cancel of the thread drops its question that waits for a write, and the core hears
// the turn as cancelled, as the agent tells a stopped turn.
#[test]
fn a_cancel_drops_the_question_that_waits_and_tells_the_core() {
    let (mut gate, writer) = gate();
    writer.expect(Path::new("/notes/a.md"));
    let waits = gate.hold(prompt("k"));
    assert!(waits.is_empty(), "the question waits: {waits:?}");
    let cancel = Cmd::agent(agent::Cmd::Cancel { key: "k".into() });
    let lets = gate.hold(cancel);
    let told: Vec<String> = lets.iter().map(|l| format!("{l:?}")).collect();
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(
        told[0].starts_with("Tell(Agent(")
            && told[0].contains("TurnEnd")
            && told[0].contains("cancelled"),
        "{told:?}"
    );
    assert!(gate.ready().is_empty(), "no question waits");
}
