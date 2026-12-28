//! The exit alone, on the test program (`test_program`): the wait while the program says that the
//! quit waits, the steps of the quit once, the wait for the changes in order that they ask, and the
//! end that gives up what did not end (ADR 0049). The tests of the exit with the app are at the
//! runtime root.
use super::super::clock;
use super::super::program::{Program, Told};
use super::super::test_program::TestProgram;
use super::super::test_route::{Cmd, Msg, SAVE, Services, TestRoute};
use super::{Exit, end, exit, last_words, leaving};
use std::sync::Arc;
use std::sync::{Condvar, Mutex};
use std::time::Duration;
use tokio::sync::mpsc::unbounded_channel;
use tokio::time;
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

/// An executor whose commands answer at once.
fn answers_now() -> Executor {
    let (results, _answers) = unbounded_channel();
    Executor::start_with(
        |command, _| vec![Msg::Did(format!("{command:?}"))],
        (),
        results,
    )
}

/// The exit of `program` with steps of the quit that end it and count their calls in `settled`;
/// the other messages of the exit go to the program; the screen counts its draws.
fn exit_counted(program: &mut TestProgram, executor: &mut Executor, settled: &mut usize) -> Exit {
    let tell = |program: &mut TestProgram, _: &Executor, told: Told| {
        if matches!(told, Told::Settle) {
            *settled += 1;
            program.ends = true;
        } else {
            let msg = program.message(told);
            drop(program.update(msg, clock::now()));
        }
    };
    let finish = |program: &mut TestProgram, _: &Executor| program.draws += 100;
    exit(program, executor, (tell, finish), |program, _| {
        program.draws += 1;
    })
}

// WRITE-7, SESSIONS-6, CORE-3: the steps of the quit, with the question about the sessions that
// run, come first, before the wait for the writes; while the program says that the quit waits,
// the loop goes on; once no write waits, the steps do not run again, the writer of the frames
// finishes, and the program ends.
#[test]
fn the_exit_waits_while_the_program_says_so() {
    let mut executor = answers_now();
    let (mut program, mut settled) = (quitting(1), 0);
    assert_eq!(
        exit_counted(&mut program, &mut executor, &mut settled),
        Exit::Waits
    );
    assert_eq!(
        (settled, program.draws),
        (1, 0),
        "the steps of the quit run before the wait"
    );
    program.waiting = 0;
    assert_eq!(
        exit_counted(&mut program, &mut executor, &mut settled),
        Exit::Ends(None)
    );
    assert_eq!(settled, 1, "the steps of the quit run once");
    assert_eq!(program.draws, 100, "the writer of the frames finishes");
}

// WRITE-7: with no quit asked there is no exit, also while a write waits.
#[test]
fn no_quit_no_exit() {
    let mut executor = answers_now();
    let mut program = TestProgram {
        waiting: 1,
        ..TestProgram::default()
    };
    let steps = (
        |_: &mut TestProgram, _: &Executor, _: Told| {},
        |_: &mut TestProgram, _: &Executor| {},
    );
    assert_eq!(leaving(&mut program, &mut executor, steps, |_, _| {}), None);
}

/// The change in order of the test of the lane runs until the test lets it go.
static HOLDS: Mutex<bool> = Mutex::new(true);
static GOES: Condvar = Condvar::new();

fn held(command: Cmd, _: &()) -> Vec<Msg> {
    drop(GOES.wait_timeout_while(HOLDS.lock().unwrap(), WITHIN * 2, |holds| *holds));
    vec![Msg::Did(format!("{command:?}"))]
}

// WRITE-7: after the steps of the quit, the exit waits for a change in order that runs, as a write
// of the config, which the executor tells the program as a fact; when it ends, the lane wakes the
// loop, and the program ends.
#[tokio::test]
async fn the_exit_waits_for_a_change_in_order() {
    let (results, _answers) = unbounded_channel();
    let mut executor = Executor::start_with(held, (), results);
    let ended = executor.change_ended();
    executor.run(Cmd::Save("config".into()));
    let (mut program, mut settled) = (quitting(0), 0);
    assert!(executor.changes_wait(), "the change waits or runs");
    assert_eq!(
        exit_counted(&mut program, &mut executor, &mut settled),
        Exit::Waits
    );
    assert_eq!(settled, 1, "the steps of the quit come first");
    assert!(program.in_order, "the exit told the program the fact");
    *HOLDS.lock().unwrap() = false;
    GOES.notify_all();
    let woke = time::timeout(WITHIN, ended.notified()).await;
    assert!(
        woke.is_ok(),
        "not within {WITHIN:?}: the wake of the end of the change"
    );
    assert!(
        !executor.changes_wait(),
        "the lane tells the end once the change ended"
    );
    assert_eq!(
        exit_counted(&mut program, &mut executor, &mut settled),
        Exit::Ends(None)
    );
    assert_eq!(settled, 1);
}

// WRITE-7, S76-6: the steps of the quit that keep zendo open, as a question about the running
// sessions, end the exit with no end of the executor; steps that ended once do not run again
// while the quit waits for the changes in order that they asked.
#[test]
fn the_steps_of_the_quit_can_keep_the_program() {
    let mut executor = answers_now();
    let mut program = quitting(0);
    let stays = (
        |_: &mut TestProgram, _: &Executor, _: Told| {},
        |_: &mut TestProgram, _: &Executor| panic!("no finish"),
    );
    assert_eq!(
        exit(&mut program, &mut executor, stays, |_, _| {}),
        Exit::Stays
    );
    program.ends = true;
    // After the notice the program gets the count of the works that stop, once (WRITE-46).
    let again = (
        |_: &mut TestProgram, _: &Executor, told: Told| {
            assert!(!matches!(told, Told::Settle), "the steps ran already");
        },
        |_: &mut TestProgram, _: &Executor| {},
    );
    assert_eq!(
        exit(&mut program, &mut executor, again, |_, _| {}),
        Exit::Ends(None)
    );
}

/// A command answers at once.
fn did(command: Cmd, _: &()) -> Vec<Msg> {
    vec![Msg::Did(format!("{command:?}"))]
}

/// Zendo ends by no panic in these tests.
fn not_stopped() -> bool {
    false
}

// WRITE-46, WRITE-47: once the steps of the quit decided it, the exit gives the services the notice
// of the quit once, tells the program how many programs still stop, and waits while they stop.
#[test]
fn the_exit_gives_the_notice_and_waits_for_the_programs_that_stop() {
    let services = Services::default();
    let (quits, stopping) = (Arc::clone(&services.quits), Arc::clone(&services.stopping));
    *stopping.lock().unwrap() = 2;
    let (results, _answers) = unbounded_channel();
    let mut executor = Executor::start_served((did, not_stopped), (), results, services);
    let (mut program, mut settled) = (quitting(0), 0);
    assert_eq!(
        exit_counted(&mut program, &mut executor, &mut settled),
        Exit::Waits
    );
    assert_eq!(
        (*quits.lock().unwrap(), program.stopping),
        (1, Some(2)),
        "the notice, and the fact"
    );
    assert_eq!(
        exit_counted(&mut program, &mut executor, &mut settled),
        Exit::Waits
    );
    assert_eq!(*quits.lock().unwrap(), 1, "the notice goes once");
    *stopping.lock().unwrap() = 0;
    assert_eq!(
        exit_counted(&mut program, &mut executor, &mut settled),
        Exit::Ends(None)
    );
}

// WRITE-46, WRITE-49: the notice of the quit waits until no write waits or failed, so that back in
// the window of the quit returns to a zendo whose services still run; the services tell no
// programs that stop before it.
#[test]
fn the_notice_waits_for_the_writes() {
    let services = Services::default();
    let (quits, stopping) = (Arc::clone(&services.quits), Arc::clone(&services.stopping));
    *stopping.lock().unwrap() = 2;
    let (results, _answers) = unbounded_channel();
    let mut executor = Executor::start_served((did, not_stopped), (), results, services);
    let (mut program, mut settled) = (quitting(1), 0);
    assert_eq!(
        exit_counted(&mut program, &mut executor, &mut settled),
        Exit::Waits
    );
    assert_eq!(
        (*quits.lock().unwrap(), program.stopping),
        (0, None),
        "no notice while a write waits"
    );
    program.waiting = 0;
    assert_eq!(
        exit_counted(&mut program, &mut executor, &mut settled),
        Exit::Waits
    );
    assert_eq!(
        (*quits.lock().unwrap(), program.stopping),
        (1, Some(2)),
        "the notice once the writes ended, and the fact"
    );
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
