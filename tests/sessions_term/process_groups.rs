//! The groups of the background processes, with a real process of the test (BG-10; ADR 0049,
//! Tests: a test that starts a program is in the root `tests/`).
use std::process;
use zendo::procs::group_exists;

// BG-10: a group that runs is known to the kernel; a group that does not run is not.
#[test]
fn the_kernel_knows_a_running_group() {
    use std::os::unix::process::CommandExt;
    // A group of the test's own: the leader of the group that the test runs in can be gone, as
    // in a run from a shell that ended.
    let mut child = process::Command::new("sleep")
        .arg("60")
        .process_group(0)
        .spawn()
        .expect("sleep starts");
    let group = child.id();
    let runs = group_exists(group);
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(runs, "the group of a process that runs");
    assert!(!group_exists(group), "the group of a process that ended");
    assert!(!group_exists(0) && !group_exists(u32::MAX));
}
