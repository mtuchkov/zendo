//! The looks at a terminal, on a thread of their own beside the one that reads its output
//! (ASYNC-1, ASYNC-3, ASYNC-7, S81-56): at most each `LOOK` it reads what changed in the terminal,
//! the word of a hook, the messages of Claude Code, the group of the program and the result of a
//! shell, and sends the changes, keyed by the terminal, with a wake of the loop. The loop reads no file and asks no process for a terminal.
use super::messages::{Inbox, Stamp};
use super::screen::Shared;
use super::watch::{Change, Look, Watch};
use crate::core::shared::session::{Message, State, output::Output};
use rustix::termios::tcgetpgrp;
use std::fs;
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};
use std::path::{Path, PathBuf};
use std::sync::Arc;
#[cfg(test)]
use std::sync::Mutex;
#[cfg(test)]
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(test)]
use std::sync::mpsc;
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};
use tokio::sync::Notify;

/// The id of a terminal: a change goes to the terminal of its id, not to a later one in its slot.
pub type Id = u64;

/// The gate of the looks of a terminal: while a test holds it, no look runs.
#[cfg(test)]
pub type Gate = Arc<Mutex<()>>;

/// The least time between two looks.
const LOOK: Duration = Duration::from_millis(100);
/// The least time between two looks at the result of a shell, which copies its output.
const RESULT_LOOK: Duration = Duration::from_millis(250);
/// Each this many looks the file of the state is read, also when its size and its time stayed:
/// two words of one size can come in one tick of the clock of the file system.
const READ_ANYWAY: u32 = 10;

/// Where a terminal sends its changes: the queue of the loop, and its wake.
#[derive(Clone)]
pub struct Tell {
    pub id: Id,
    pub to: Sender<(Id, Change)>,
    pub wake: Arc<Notify>,
}

impl Tell {
    /// The changes go to the loop, with one wake; none: no wake.
    pub fn send(&self, changes: Vec<Change>) {
        if changes.is_empty() {
            return;
        }
        changes
            .into_iter()
            .for_each(|change| drop(self.to.send((self.id, change))));
        self.wake.notify_one();
    }

    /// A terminal of a test whose changes go nowhere.
    #[cfg(test)]
    pub fn nowhere() -> Tell {
        Tell {
            id: 0,
            to: mpsc::channel().0,
            wake: Arc::default(),
        }
    }
}

/// Whether a shell with the pid `pid` runs a command, from the foreground process group `group` of
/// its terminal: a group that is not the shell runs a command (TERM-18). None when the group or the
/// pid is not known: the look tells nothing.
pub fn runs_a_command(group: Option<i32>, pid: Option<u32>) -> Option<bool> {
    group
        .zip(pid)
        .map(|(group, pid)| i64::from(group) != i64::from(pid))
}

/// The foreground process group of the terminal whose file is `file`. None when the file is no
/// terminal, or when the terminal has no foreground group.
pub fn foreground(file: BorrowedFd<'_>) -> Option<i32> {
    tcgetpgrp(file)
        .ok()
        .map(|group| group.as_raw_nonzero().get())
}

/// The files of the hooks of a session: the word of its state, and its messages for Claude Code.
pub struct Hooks {
    pub state: PathBuf,
    pub inbox: Option<Inbox>,
}

/// The rules of a terminal and what its thread reads for them.
pub struct Teller {
    watch: Watch,
    tell: Tell,
    shell: bool,
    hooks: Option<(Stamp, Hooks)>,
    pid: Option<u32>,
    /// Text waits for the prompt: the loop sets it.
    wants: Arc<AtomicBool>,
    looked: Option<Instant>,
    looks: u32,
    /// The time of the last output, or the start.
    printed: Instant,
    /// The last look at the result of a shell, and the result.
    result: (Option<Instant>, Option<Output>),
    /// The looks that ended, with their changes sent: a test counts them.
    #[cfg(test)]
    done: Arc<AtomicUsize>,
    /// The gate of the looks: while a test holds it, no look runs, and the next one waits.
    #[cfg(test)]
    gate: Gate,
}

impl Teller {
    pub fn new(
        (shell, started): (bool, Instant),
        tell: Tell,
        hooks: Option<Hooks>,
        pid: Option<u32>,
        wants: Arc<AtomicBool>,
    ) -> Teller {
        let hooks = hooks.map(|hooks| (Stamp::default(), hooks));
        Teller {
            watch: Watch::new(shell, started),
            tell,
            shell,
            hooks,
            pid,
            wants,
            looked: None,
            looks: 0,
            printed: started,
            result: (None, None),
            #[cfg(test)]
            done: Arc::default(),
            #[cfg(test)]
            gate: Arc::default(),
        }
    }

    /// The count of the looks that ended, with their changes sent.
    #[cfg(test)]
    pub fn looks(&self) -> Arc<AtomicUsize> {
        Arc::clone(&self.done)
    }

    /// The gate of the looks, for a test that holds them.
    #[cfg(test)]
    pub fn gate(&self) -> Gate {
        Arc::clone(&self.gate)
    }

    /// The program printed at `at`.
    pub fn printed(&mut self, at: Instant) {
        self.printed = at;
        self.watch.printed(at);
    }

    /// Where the end of the program goes.
    pub fn ender(&self) -> Tell {
        self.tell.clone()
    }

    /// A look at `now`, when `LOOK` passed since the last one: the changes go to the loop.
    pub fn look(&mut self, file: &OwnedFd, screen: &Shared, now: Instant) {
        #[cfg(test)]
        let gate = self.gate();
        #[cfg(test)]
        let _held = gate.lock().unwrap();
        if self
            .looked
            .is_some_and(|at| now.saturating_duration_since(at) < LOOK)
        {
            return;
        }
        self.looked = Some(now);
        self.looks = self.looks.wrapping_add(1);
        let (hook, messages) = self.hooks();
        let busy = self.busy(file);
        let result = self.result(screen, busy, now);
        let mut changes = self.watch.look(Look {
            now,
            hook,
            busy,
            result,
            wants_ready: self.wants.load(Ordering::SeqCst),
        });
        if !messages.is_empty() {
            changes.push(Change::Messages(messages));
        }
        self.tell.send(changes);
        #[cfg(test)]
        self.done.fetch_add(1, Ordering::SeqCst);
    }

    /// The word of the hook when its file changed, and the new messages.
    fn hooks(&mut self) -> (Option<State>, Vec<Message>) {
        let Some((stamp, hooks)) = self.hooks.as_mut() else {
            return (None, Vec::new());
        };
        let read = stamp.changed(&hooks.state) || self.looks.is_multiple_of(READ_ANYWAY);
        let messages = hooks.inbox.as_mut().map(Inbox::take).unwrap_or_default();
        (read.then(|| hook_state(&hooks.state)).flatten(), messages)
    }

    /// A shell runs a command: the foreground process group of the terminal is not the shell. A
    /// look that reads no group counts the shell as free: a terminal without a foreground group
    /// has a shell that did not start yet or is gone. The look of the quit keeps the fact of this
    /// thread there instead (`Cli::busy_now`).
    fn busy(&self, file: &OwnedFd) -> bool {
        self.shell && runs_a_command(foreground(file.as_fd()), self.pid).unwrap_or(false)
    }

    /// The result of the command of a shell, looked at each `RESULT_LOOK`: a free quiet shell
    /// ends its command first (TERM-27). The look takes the screen with the lock that the reader
    /// gives way to, so that a flood does not hold back the change *busy* (ASYNC-1, TERM-18).
    fn result(&mut self, screen: &Shared, busy: bool, now: Instant) -> Option<Output> {
        if !self.shell
            || self
                .result
                .0
                .is_some_and(|at| now.saturating_duration_since(at) < RESULT_LOOK)
        {
            return self.result.1.clone();
        }
        let mut parser = screen.lock();
        let recorder = &mut parser.callbacks_mut().1;
        recorder.poll_free(busy, self.printed, now);
        self.result = (Some(now), recorder.result());
        self.result.1.clone()
    }
}

/// The state in the file of a session, if a hook wrote one.
fn hook_state(path: &Path) -> Option<State> {
    match fs::read_to_string(path).ok()?.trim() {
        "works" => Some(State::Works),
        "waits" => Some(State::Waits),
        "idle" => Some(State::Idle),
        _ => None,
    }
}

#[cfg(test)]
#[path = "teller_tests.rs"]
mod tests;
