//! The stop of the programs of the terminals (SESSIONS-19, TERM-18, S81-53): the thread that waits
//! for each program stops it off the loop; at the end of the exit, the programs that did not end
//! within its limit are killed with their process groups, and so is the command in the foreground
//! of each terminal (S81-70). A background job of a shell, in a group of its own, stays.
use super::{Cli, Sessions};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// A program that a stop asked to end: its pid, the group in the foreground of its terminal at the
/// stop, and whether its waiter reaped it.
pub struct Stopped {
    pub(super) pid: Option<u32>,
    pub(super) foreground: Option<i32>,
    pub(super) reaped: Arc<AtomicBool>,
}

impl Stopped {
    fn ended(&self) -> bool {
        self.reaped.load(Ordering::SeqCst)
    }

    /// Kill the program and its process group. Its waiter did not reap it, so the pid is still
    /// the program's.
    fn kill(&self) {
        let Some(pid) = self.pid.and_then(|pid| rustix::process::Pid::from_raw(i32::try_from(pid).ok()?)) else { return };
        let _ = rustix::process::kill_process_group(pid, rustix::process::Signal::KILL);
        let _ = rustix::process::kill_process(pid, rustix::process::Signal::KILL);
    }

    /// Kill the group in the foreground of the terminal, when it is not the group of the program:
    /// a command that a shell runs, which the hang-up of the shell does not end (S81-70).
    fn kill_foreground(&self) {
        let group = self.foreground.filter(|group| self.pid.is_none_or(|pid| i64::from(*group) != i64::from(pid)));
        if let Some(group) = group.and_then(rustix::process::Pid::from_raw) {
            let _ = rustix::process::kill_process_group(group, rustix::process::Signal::KILL);
        }
    }
}

/// How often the end looks whether the programs ended.
const LOOK: Duration = Duration::from_millis(10);

impl Sessions {
    /// Stop each session: the threads of the terminals stop the programs.
    pub fn stop_all(&mut self) {
        let stopped: Vec<Stopped> = self.slots.iter_mut().filter_map(Option::take).map(Cli::stop).collect();
        self.stopped.extend(stopped);
    }

    /// The end of the exit: each session stops, the end waits for the programs until `until`,
    /// the end of the limit of the exit (WRITE-7), and kills each one that is left.
    pub fn finish(&mut self, until: Instant) {
        self.stop_all();
        while self.stopped.iter().any(|program| !program.ended()) && Instant::now() < until {
            std::thread::sleep(LOOK);
        }
        for program in self.stopped.drain(..) {
            program.kill_foreground();
            if !program.ended() {
                program.kill();
            }
        }
    }
}

/// The sessions stop with the service, with no wait.
impl Drop for Sessions {
    fn drop(&mut self) {
        self.stop_all();
    }
}
