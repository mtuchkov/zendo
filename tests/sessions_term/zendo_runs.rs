//! Whether a zendo of a number runs, for a folder of a delete that did not finish, with real
//! processes (FILES-151; ADR 0049, Tests: a test that starts a program is in the root `tests/`).
use std::process;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use zendo::board::{proc_there, zendo_runs};
use zendo::procs;

// FILES-151: the process of the test is there, with the name of this program and its start: it
// counts as a zendo for a folder that went aside after it started, and not for one that went aside
// before.
#[test]
fn this_process_is_a_zendo_for_a_folder_set_aside_after_its_start() {
    let own = process::id();
    assert_eq!(proc_there(own), Some(true));
    assert!(procs::name(own).is_some(), "the name of the program");
    let started = procs::started(own);
    assert!(
        started.is_some_and(|at| at <= SystemTime::now()),
        "{started:?}"
    );
    assert!(zendo_runs(own, Some(SystemTime::now())));
    assert!(
        !zendo_runs(own, Some(UNIX_EPOCH)),
        "a folder set aside before the start"
    );
}

// FILES-151: a child of another program is there, but it is no zendo.
#[test]
fn a_child_of_another_program_is_no_zendo() {
    let mut child = process::Command::new("sleep")
        .arg("60")
        .spawn()
        .expect("sleep starts");
    let pid = child.id();
    let (there, name) = (proc_there(pid), procs::name(pid));
    let runs = zendo_runs(pid, Some(SystemTime::now()));
    child.kill().unwrap();
    child.wait().unwrap();
    assert_eq!(there, Some(true));
    assert_eq!(name.as_deref(), Some("sleep"));
    assert!(!runs, "another program is no zendo");
}

// FILES-151: a process that ended is not there, and is no zendo.
#[test]
fn an_ended_process_is_not_there() {
    let mut child = process::Command::new("true").spawn().expect("true starts");
    let pid = child.id();
    child.wait().unwrap();
    assert_eq!(proc_there(pid), Some(false));
    assert!(!zendo_runs(pid, Some(SystemTime::now())));
}

// FILES-151: the start of a process is a time of the wall clock, as the change time of a folder is:
// a child started after `before` started between `before`, less the whole seconds of the boot time
// of Linux, and now.
#[test]
fn the_start_of_a_process_is_a_time_of_the_wall_clock() {
    let before = SystemTime::now();
    let mut child = process::Command::new("sleep")
        .arg("60")
        .spawn()
        .expect("sleep starts");
    let started = procs::started(child.id());
    let now = SystemTime::now();
    child.kill().unwrap();
    child.wait().unwrap();
    let earliest = before - Duration::from_secs(2);
    assert!(
        started.is_some_and(|at| earliest <= at && at <= now),
        "{started:?}"
    );
}
