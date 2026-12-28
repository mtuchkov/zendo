//! The processes of zendo and the background processes of the agent among them
//! (docs/zendo/background.md, ADR 0016, ADR 0023): the values and the pure reading of the list are
//! `core::shared::procs`; this module reads the list from the system.
use crate::core::shared::procs::Proc;
use rustix::process::{Pid, Signal, getpgrp, kill_process_group};
#[cfg(target_os = "linux")]
use std::path::Path;
#[cfg(any(target_os = "linux", target_os = "macos"))]
use std::process as std_process;
use std::time::SystemTime;

mod linux;
#[cfg(target_os = "macos")]
mod macos;

/// The processes of zendo now: only its own tree, so that zendo starts no program each second and
/// does not list the other processes of the computer. A Linux kernel without the `children` files
/// gives none.
#[cfg(target_os = "linux")]
pub fn list() -> Vec<Proc> {
    linux::tree(Path::new("/proc"), std_process::id()).unwrap_or_default()
}

/// The processes of zendo now, from libproc (ADR 0023).
#[cfg(target_os = "macos")]
pub fn list() -> Vec<Proc> {
    macos::tree(std_process::id())
}

/// No process tree on other systems: no background processes.
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub fn list() -> Vec<Proc> {
    Vec::new()
}

/// The group of zendo itself.
fn own_group() -> Option<u32> {
    u32::try_from(Pid::as_raw(Some(getpgrp()))).ok()
}

/// True while the process `pid` runs: it is there, and not a zombie. zendo reads it from
/// `/proc/<pid>` or libproc, and sends no signal.
#[cfg(target_os = "linux")]
pub fn runs(pid: u32) -> bool {
    linux::leader_runs(Path::new("/proc"), pid)
}

#[cfg(target_os = "macos")]
pub fn runs(pid: u32) -> bool {
    macos::runs(pid)
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub fn runs(_pid: u32) -> bool {
    false
}

/// The name of the program of the process `pid`, from `/proc/<pid>/comm` or libproc, with no
/// program started; none where zendo cannot read it.
#[cfg(target_os = "linux")]
pub fn name(pid: u32) -> Option<String> {
    linux::name(Path::new("/proc"), pid)
}

#[cfg(target_os = "macos")]
pub fn name(pid: u32) -> Option<String> {
    macos::name(pid)
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub fn name(_pid: u32) -> Option<String> {
    None
}

/// The time when the process `pid` started, from `/proc` or libproc; none where zendo cannot read
/// it.
#[cfg(target_os = "linux")]
pub fn started(pid: u32) -> Option<SystemTime> {
    linux::started(Path::new("/proc"), pid)
}

#[cfg(target_os = "macos")]
pub fn started(pid: u32) -> Option<SystemTime> {
    macos::started(pid)
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub fn started(_pid: u32) -> Option<SystemTime> {
    None
}

/// The start time of the process `pid`, so that another process with the same id does not count
/// (BOARD-30): the clock ticks after boot of `/proc/<pid>/stat` on Linux, the microseconds since
/// the Unix epoch of libproc on macOS. None where zendo cannot read it.
#[cfg(target_os = "linux")]
pub fn start(pid: u32) -> Option<u64> {
    linux::start(Path::new("/proc"), pid)
}

#[cfg(target_os = "macos")]
pub fn start(pid: u32) -> Option<u64> {
    macos::start(pid)
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub fn start(_pid: u32) -> Option<u64> {
    None
}

/// True while the group `pgid` runs, also after it left the tree of zendo (BG-10): its leader runs.
/// zendo reads it from `/proc/<pgid>` or libproc, and sends no signal (ADR 0023).
#[cfg(target_os = "linux")]
pub fn group_exists(pgid: u32) -> bool {
    pgid > 0 && runs(pgid)
}

#[cfg(target_os = "macos")]
pub fn group_exists(pgid: u32) -> bool {
    macos::group_exists(pgid)
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub fn group_exists(_pgid: u32) -> bool {
    false
}

/// True when zendo may signal the group `pgid`: not 0 (the group of the caller), not 1 (every
/// process), and not the group of zendo itself, which must be known (BG-3).
pub fn may_stop(pgid: u32, own: Option<u32>) -> bool {
    pgid > 1 && own.is_some_and(|o| o != pgid)
}

/// Ask the group to end, or end it by force (BG-3, BG-9). False when `may_stop` refuses the group:
/// no signal goes out.
pub fn stop(pgid: u32, force: bool) -> bool {
    if !may_stop(pgid, own_group()) {
        return false;
    }
    let Some(pid) = i32::try_from(pgid).ok().and_then(Pid::from_raw) else {
        return false;
    };
    let _ = kill_process_group(pid, if force { Signal::KILL } else { Signal::TERM });
    true
}

#[cfg(test)]
#[path = "procs_tests.rs"]
mod tests;
