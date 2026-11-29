//! The executor alone, with a command that takes as long as the test says.
use std::time::{Duration, Instant};

use tokio::sync::mpsc::unbounded_channel;

use super::{Context, Executor};
use crate::app::{Cmd, Msg, Own};

/// A write that takes the milliseconds that its text names, and answers with its text.
fn slow(command: Cmd, _: &Context) -> Vec<Msg> {
    let Cmd::Write { file, text } = command else { panic!("not a write: {command:?}") };
    std::thread::sleep(Duration::from_millis(text.parse().unwrap_or(0)));
    vec![Msg::Wrote { file, failure: Some(text) }]
}

fn write(millis: u64) -> Cmd {
    Cmd::Write { file: Own::State, text: millis.to_string() }
}

fn text(msg: Option<Msg>) -> String {
    match msg {
        Some(Msg::Wrote { failure: Some(text), .. }) => text,
        other => panic!("not the answer of a write: {other:?}"),
    }
}

#[tokio::test]
async fn a_command_does_not_hold_its_caller() {
    // ASYNC-1, COMMAND-6: `run` returns at once, and the result comes later as a message.
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(slow, Context::default(), results);
    let asked = Instant::now();
    executor.run(write(300));
    assert!(asked.elapsed() < Duration::from_millis(100), "the caller waited for the command");
    assert!(answers.try_recv().is_err(), "the command ended at once");
    assert_eq!(text(answers.recv().await), "300");
    executor.finish();
}

#[tokio::test]
async fn writes_end_in_the_order_of_their_requests() {
    // WRITE-1: the first write is the slow one, and its answer still comes first.
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(slow, Context::default(), results);
    [200, 50, 0].into_iter().for_each(|millis| executor.run(write(millis)));
    let order = [text(answers.recv().await), text(answers.recv().await), text(answers.recv().await)];
    assert_eq!(order, ["200", "50", "0"]);
    executor.finish();
}

#[test]
fn the_exit_waits_for_the_writes() {
    // WRITE-7: `finish` returns when each write that was asked for is done.
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start_with(slow, Context::default(), results);
    executor.run(write(150));
    executor.run(write(0));
    executor.finish();
    assert_eq!([text(answers.try_recv().ok()), text(answers.try_recv().ok())], ["150", "0"]);
}
