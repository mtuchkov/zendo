//! The stop of the programs of the terminals (SESSIONS-19, TERM-18, S81-53): the thread that waits
//! for each program stops it off the loop. At the end of the exit, what did not end within its limit
//! is killed: the program while its waiter has not reaped it, and the group in the foreground of its
//! terminal when that is not the group of the program and is still in its session, the job of an
//! interactive shell (S81-70, S81-81, S81-100). The group of the program is not killed: it holds what
//! the user keeps, such as a server that a tool started with `nohup` (C46).
use super::{Cli, Sessions};
use rustix::process::{Pid, Signal, getsid, kill_process, kill_process_group};
use std::os::fd::{AsFd, OwnedFd};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

/// A program that a stop asked to end: its pid, which is also its process group and its session,
/// a copy of the master of its terminal, the group in the foreground at the stop, and whether its
/// waiter reaped it.
pub struct Stopped {
    pub(super) pid: Option<u32>,
    pub(super) master: Option<OwnedFd>,
    pub(super) foreground: Option<i32>,
    pub(super) reaped: Arc<AtomicBool>,
}

impl Stopped {
    fn pid(&self) -> Option<Pid> {
        self.pid
            .and_then(|pid| Pid::from_raw(i32::try_from(pid).ok()?))
    }

    fn ended(&self) -> bool {
        self.reaped.load(Ordering::SeqCst)
    }

    /// The group in the foreground of the terminal: read again from the terminal, or the one of the
    /// stop when the terminal has no session any more. Only a group of the session of the program
    /// counts: an id that another session took is not ours (S81-81).
    fn foreground(&self) -> Option<Pid> {
        let now = self
            .master
            .as_ref()
            .and_then(|fd| super::teller::foreground(fd.as_fd()));
        let group = now.or(self.foreground).and_then(Pid::from_raw)?;
        let ours = getsid(Some(group))
            .ok()
            .zip(self.pid())
            .is_some_and(|(sid, pid)| sid == pid);
        (ours && Some(group) != self.pid()).then_some(group)
    }

    /// Something of it is still there to kill: the program, or a job in the foreground of its
    /// terminal. A stop with nothing left keeps no id, so an id that the system gives again later
    /// is never killed (S81-81, S81-100).
    fn left(&self) -> bool {
        !self.ended() || self.foreground().is_some()
    }

    /// Kill what is left: the job in the foreground of the terminal, and the program while its
    /// waiter has not reaped it, so its pid is still the program's.
    fn kill(&self) {
        if let Some(group) = self.foreground() {
            let _ = kill_process_group(group, Signal::KILL);
        }
        if let Some(pid) = self.pid().filter(|_| !self.ended()) {
            let _ = kill_process(pid, Signal::KILL);
        }
    }
}

/// How often the end looks whether the programs ended.
const LOOK: Duration = Duration::from_millis(10);

impl Sessions {
    /// Stop each session: the threads of the terminals stop the programs. A stop of before whose
    /// program and groups are gone is forgotten (S81-81).
    pub fn stop_all(&mut self) {
        self.stopped.retain(Stopped::left);
        let stopped: Vec<Stopped> = self
            .slots
            .iter_mut()
            .filter_map(Option::take)
            .map(Cli::stop)
            .collect();
        self.stopped.extend(stopped);
    }

    /// The programs that a stop asked to end and that have not ended (WRITE-46).
    pub fn stopping(&self) -> usize {
        self.stopped
            .iter()
            .filter(|program| !program.ended())
            .count()
    }

    /// Kill what is left of the programs that a stop asked to end (WRITE-47).
    pub fn kill_left(&mut self) {
        self.stopped.retain(Stopped::left);
        self.stopped.drain(..).for_each(|program| program.kill());
    }

    /// The end of the exit: each session stops, the end waits for the programs until `until`,
    /// the end of the limit of the exit (WRITE-7), and kills what is left.
    pub fn finish(&mut self, until: Instant) {
        self.stop_all();
        while self.stopped.iter().any(|program| !program.ended()) && Instant::now() < until {
            thread::sleep(LOOK);
        }
        self.stopped.retain(Stopped::left);
        self.stopped.drain(..).for_each(|program| program.kill());
    }
}

/// The sessions stop with the service, with no wait.
impl Drop for Sessions {
    fn drop(&mut self) {
        self.stop_all();
    }
}
