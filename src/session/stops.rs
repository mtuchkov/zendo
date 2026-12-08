//! The stop of the programs of the terminals (SESSIONS-19, TERM-18, S81-53): the thread that waits
//! for each program stops it off the loop. At the end of the exit, what did not end within its limit
//! is killed: the program with its process group, and the group in the foreground of its terminal
//! when that group is still in the session of the program (S81-70, S81-81). A job that the user put
//! out of the hang-up in a group of its own stays.
use super::{Cli, Sessions};
use rustix::process::{Pid, Signal};
use std::os::fd::OwnedFd;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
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
        self.pid.and_then(|pid| Pid::from_raw(i32::try_from(pid).ok()?))
    }

    fn ended(&self) -> bool {
        self.reaped.load(Ordering::SeqCst)
    }

    /// The group in the foreground of the terminal: read again from the terminal, or the one of the
    /// stop when the terminal has no session any more. Only a group of the session of the program
    /// counts: an id that another session took is not ours (S81-81).
    fn foreground(&self) -> Option<Pid> {
        let now = self.master.as_ref().and_then(|fd| rustix::termios::tcgetpgrp(fd).ok());
        let group = now.or_else(|| self.foreground.and_then(Pid::from_raw))?;
        let ours = rustix::process::getsid(Some(group)).ok().zip(self.pid()).is_some_and(|(sid, pid)| sid == pid);
        (ours && Some(group) != self.pid()).then_some(group)
    }

    /// Something of it is still there: the program, a process of its group, or its group in the
    /// foreground. A stop with nothing left keeps no id, so an id that the system gives again
    /// later is never killed (S81-81).
    fn left(&self) -> bool {
        let group = self.pid().is_some_and(|pid| rustix::process::test_kill_process_group(pid).is_ok());
        !self.ended() || group || self.foreground().is_some()
    }

    /// Kill what is left: the group in the foreground of the terminal, the group of the program, and
    /// the program while its waiter has not reaped it, so its pid is still the program's.
    fn kill(&self) {
        if let Some(group) = self.foreground() {
            let _ = rustix::process::kill_process_group(group, Signal::KILL);
        }
        let Some(pid) = self.pid() else { return };
        let _ = rustix::process::kill_process_group(pid, Signal::KILL);
        if !self.ended() {
            let _ = rustix::process::kill_process(pid, Signal::KILL);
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
        let stopped: Vec<Stopped> = self.slots.iter_mut().filter_map(Option::take).map(Cli::stop).collect();
        self.stopped.extend(stopped);
    }

    /// The end of the exit: each session stops, the end waits for the programs until `until`,
    /// the end of the limit of the exit (WRITE-7), and kills what is left.
    pub fn finish(&mut self, until: Instant) {
        self.stop_all();
        while self.stopped.iter().any(|program| !program.ended()) && Instant::now() < until {
            std::thread::sleep(LOOK);
        }
        self.stopped.drain(..).for_each(|program| program.kill());
    }
}

/// The sessions stop with the service, with no wait.
impl Drop for Sessions {
    fn drop(&mut self) {
        self.stop_all();
    }
}
