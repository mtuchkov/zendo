//! The exit alone, on the test program (`test_program`): the wait for the answers of the writes,
//! the time limit, a quit that an answer takes back, and the end that gives up what did not end
//! (ADR 0049). The tests of the exit with the app are at the runtime root.
use super::super::test_program::TestProgram;
use super::super::test_route::{Cmd, Msg, SAVE, TestRoute};
use super::{Left, end, last_words, leave};
use std::sync::{Condvar, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::mpsc::unbounded_channel;
use zendo_test_support::testing::waits::WITHIN;

type Executor = super::super::Executor<TestRoute>;

/// A program that quits and waits for `waiting` writes.
fn quitting(waiting: usize) -> TestProgram {
    TestProgram {
        quit: true,
        waiting,
        ..TestProgram::default()
    }
}

// WRITE-7: the exit takes the answers of the writes and draws while it waits; it ends when no
// write waits, before its limit.
#[tokio::test]
async fn the_exit_ends_when_the_writes_are_done() {
    let (results, mut answers) = unbounded_channel();
    let mut program = quitting(2);
    results.send(Msg::Did("first".into())).unwrap();
    results.send(Msg::Did("second".into())).unwrap();
    let left = leave(
        &mut program,
        &mut answers,
        WITHIN,
        |program, msg| drop(program.update_now(msg)),
        |program| program.draws += 1,
    )
    .await;
    assert_eq!(left, Left::Ends);
    assert_eq!(program.took, ["first", "second"]);
    assert_eq!(
        program.draws, 3,
        "a draw at the start and after each answer"
    );
}

// WRITE-3, FAIL-1: an answer that takes the quit back, as a write that fails at the exit, keeps
// the program open, and the exit draws it.
#[tokio::test]
async fn an_answer_that_takes_the_quit_back_keeps_the_program() {
    let (results, mut answers) = unbounded_channel();
    let mut program = quitting(1);
    results.send(Msg::Did("stay".into())).unwrap();
    let left = leave(
        &mut program,
        &mut answers,
        WITHIN,
        |program, msg| drop(program.update_now(msg)),
        |program| program.draws += 1,
    )
    .await;
    assert_eq!(left, Left::Stays);
    assert!(!program.quit && program.draws == 2);
}

// WRITE-7: the exit waits for the answers at most to its limit, and then ends.
#[tokio::test]
async fn the_exit_ends_at_its_limit() {
    let (_results, mut answers) = unbounded_channel::<Msg>();
    let mut program = quitting(1);
    let asked = Instant::now();
    let left = leave(
        &mut program,
        &mut answers,
        Duration::from_millis(50),
        |program, msg| drop(program.update_now(msg)),
        |_| {},
    )
    .await;
    assert_eq!(left, Left::Ends);
    assert!(asked.elapsed() >= Duration::from_millis(50) && program.waiting == 1);
}

/// The save of the test of the end runs until the test lets it go.
static HANGS: Mutex<bool> = Mutex::new(true);
static LET_GO: Condvar = Condvar::new();

fn hangs(command: Cmd, _: &()) -> Vec<Msg> {
    drop(LET_GO.wait_timeout_while(HANGS.lock().unwrap(), WITHIN * 2, |hangs| *hangs));
    vec![Msg::Did(format!("{command:?}"))]
}

// WRITE-7, FAIL-7: the end gives the executor the rest of the limit; a save that does not end
// in it is given up: the program says why in a full step, and the executor does not wait for it
// at its drop.
#[test]
fn the_end_gives_up_a_save_that_does_not_end_and_says_why() {
    let (results, _answers) = unbounded_channel();
    let mut executor = Executor::start_with(hangs, (), results);
    executor.run(Cmd::Save("hangs".into()));
    let mut program = quitting(0);
    let why = end(
        &mut program,
        &mut executor,
        Duration::from_millis(100),
        |program, _| program.draws += 1,
    );
    let words = format!("gave up {SAVE}; 0 not sent");
    assert_eq!(why.as_deref(), Some(words.as_str()));
    assert_eq!(program.said, [format!("said:{words}")]);
    assert_eq!(program.draws, 1, "the words are drawn");
    *HANGS.lock().unwrap() = false;
    LET_GO.notify_all();
}

// WRITE-7: the words after the exit name the sync of the notes when they wait for it.
#[test]
fn the_last_words_name_the_sync_of_the_notes() {
    assert_eq!(
        last_words("a write did not end", true),
        "zendo: a write did not end; the notes sync at the next start"
    );
    assert_eq!(last_words("bye", false), "zendo: bye");
}

impl TestProgram {
    /// One step of the program, now.
    fn update_now(&mut self, msg: Msg) -> Vec<Cmd> {
        use super::super::program::Program;
        self.update(msg, super::super::clock::now())
    }
}
