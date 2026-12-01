//! The executor alone, with a command that takes as long as the test says.
use std::time::{Duration, Instant};

use tokio::sync::mpsc::unbounded_channel;

use super::{Context, Executor};
use crate::core::app::{Cmd, Msg, Own};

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

/// The next look at the disk among the results, within `wait`.
async fn next_look(answers: &mut tokio::sync::mpsc::UnboundedReceiver<Msg>, wait: Duration) -> Option<crate::docs::disk::Seen> {
    let end = tokio::time::Instant::now() + wait;
    loop {
        match tokio::time::timeout_at(end, answers.recv()).await {
            Ok(Some(Msg::DiskSeen(seen))) => return Some(*seen),
            Ok(Some(_)) => {}
            _ => return None,
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_look_of_the_core_and_the_source_of_the_disk_tell_one_sequence() {
    // SUB-3, TICKET-1: the source of the disk looks first; then a note comes, and a look that the
    // core asked for tells two notes. The note goes: the source tells it, because it compares the
    // disk with the last fact that the core got, also from a look of the core.
    let root = std::env::temp_dir().join(format!("zendo-executor-looks-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("docs")).unwrap();
    std::fs::write(root.join("docs/a.md"), "# A\n").unwrap();
    let look = crate::docs::disk::Look { root: root.clone(), notes: root.join("docs"), number: 1, ..Default::default() };
    let (results, mut answers) = unbounded_channel();
    let mut executor = Executor::start(Context::new(root.clone()), results);
    executor.subscribe(&[crate::core::app::Sub::Disk(look.clone())]);
    let first = next_look(&mut answers, Duration::from_secs(3)).await.expect("the first look of the source");
    assert_eq!(first.notes.0, 1);
    std::fs::write(root.join("docs/b.md"), "# B\n").unwrap();
    executor.run(Cmd::LookAtDisk(look));
    let by_core = next_look(&mut answers, Duration::from_secs(3)).await.expect("the look of the core");
    assert_eq!(by_core.notes.0, 2);
    std::fs::remove_file(root.join("docs/b.md")).unwrap();
    let told = next_look(&mut answers, Duration::from_millis(2500)).await;
    executor.subscribe(&[]);
    executor.finish();
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(told.map(|seen| seen.notes.0), Some(1), "the source tells that the note is gone");
}
