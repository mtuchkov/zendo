//! The commands of the loop, with a buffer in the place of the terminal, on the test program
//! (`test_program`) (ADR 0049).
use super::run_to;
use crate::runtime::platform::Executor;
use crate::runtime::platform::test_program::TestProgram;
use crate::runtime::platform::test_route::{Cmd, Msg, Services, TestRoute};
use std::sync::Arc;
use tokio::sync::mpsc::unbounded_channel;
use tokio::time;
use zendo_test_support::testing::waits::WITHIN;

/// Answers with the command that came to a thread of the executor.
fn names(command: Cmd, _: &()) -> Vec<Msg> {
    vec![Msg::Did(format!("{command:?}"))]
}

fn silent() -> bool {
    false
}

// ASYNC-2: the loop is the one writer of the terminal. The bytes of a copy, an escape sequence and
// the bell are written when the loop gives the commands of a step, before its next frame; only the
// copy goes on to a service, away from the loop. Where the program plays the sound itself, no bell
// goes to the terminal (ATTN-12).
#[tokio::test]
async fn the_loop_writes_the_copy_and_the_bell_to_the_terminal_itself() {
    let (results, mut answers) = unbounded_channel();
    let services = Services::default();
    let taken = Arc::clone(&services.taken);
    let executor = Executor::<TestRoute>::start_serving(names, (), results, services);
    let mut terminal: Vec<u8> = Vec::new();
    let commands = vec![
        Cmd::Bytes("\x1b[1m".into()),
        Cmd::Copy("hello".into()),
        Cmd::Ring,
    ];
    run_to(
        &TestProgram::default(),
        &executor,
        commands,
        &mut terminal,
        silent,
    );
    assert_eq!(
        String::from_utf8_lossy(&terminal),
        "\x1b[1mcopy:hello\x07",
        "written before `run_to` returns"
    );
    let taken = taken.lock().unwrap().clone();
    assert_eq!(taken, ["hello"], "a service takes the copy");
    drop(executor);
    assert!(
        answers.try_recv().is_err(),
        "no command went to a thread of the executor"
    );
    let (results, _answers) = unbounded_channel();
    let executor = Executor::<TestRoute>::start_with(names, (), results);
    let mut terminal: Vec<u8> = Vec::new();
    run_to(
        &TestProgram::default(),
        &executor,
        vec![Cmd::Ring],
        &mut terminal,
        || true,
    );
    assert!(terminal.is_empty());
}

// MOUSE-2, COMP-6, ADR 0043: the loop reads the last frame for a read of the screen, and the
// answer reaches the queue of the executor once, as the program builds it.
#[tokio::test]
async fn the_read_of_the_screen_answers_the_pointer() {
    let (results, mut answers) = unbounded_channel();
    let executor = Executor::<TestRoute>::start_with(names, (), results);
    run_to(
        &TestProgram::default(),
        &executor,
        vec![Cmd::ReadScreen],
        &mut Vec::new(),
        silent,
    );
    let answer = time::timeout(WITHIN, answers.recv()).await;
    assert!(
        matches!(&answer, Ok(Some(Msg::Did(read))) if read.starts_with("read:")),
        "the answer of the read: {answer:?}"
    );
    drop(executor);
    assert!(
        answers.try_recv().is_err(),
        "one answer, and no command went to the executor"
    );
}
