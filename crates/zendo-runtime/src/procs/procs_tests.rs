use super::{group_exists, may_stop};
use std::process;

// BG-3, BG-9: zendo signals only the group of a background process: never group 0 (the group of
// the caller), group 1 (every process), or the group of zendo itself; and nothing while the group of
// zendo is unknown.
#[test]
fn zendo_never_signals_its_own_group() {
    assert!(may_stop(230, Some(100)));
    assert!(!may_stop(100, Some(100)), "the group of zendo");
    assert!(!may_stop(0, Some(100)) && !may_stop(1, Some(100)));
    assert!(!may_stop(230, None), "the group of zendo is unknown");
}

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
