//! One Claude Code process in a pseudo terminal, with its screen in a terminal emulator.

use super::Resume;
use super::messages::Inbox;
use super::output::Recorder;
use super::teller::{Hooks, Id, Tell, Teller};
use crate::core::shared::session::Command;
use crate::mcp;
use crate::setup::exe;
use crate::text::{codex_hooks, hooks};
use portable_pty::{CommandBuilder, MasterPty, PtySize};
use rustix::io::fcntl_dupfd_cloexec;
use std::collections::BTreeMap;
use std::num::NonZeroU16;
use std::os::fd::BorrowedFd;
use std::path::{Path, PathBuf};
#[cfg(test)]
use std::sync::Weak;
#[cfg(test)]
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use std::{fs, io as std_io};
use tokio::sync::Notify;

/// Lines of the screen kept after they scroll off it.
const SCROLLBACK: usize = 2000;

use super::screen::{Replies, Shared};
use super::shells::{agent_env_for_shell, for_terminal};

type Screen = Arc<Shared>;

pub struct Cli {
    /// The terminal among the ones that ran: its changes go to it only.
    id: Id,
    pid: Option<u32>,
    /// The master of the terminal, for its size only: its open file does not block, and the
    /// threads of `pty_io` read and write it (S81-45).
    master: Box<dyn MasterPty + Send>,
    /// The input of the program, the flag that keeps the threads of its terminal (S81-37), and the
    /// stop of the program.
    threads: super::pty_io::Threads,
    screen: Screen,
    last_output: Arc<Mutex<Instant>>,
    /// The file of the state of a session, which its hooks write; none for a shell.
    state_file: Option<PathBuf>,
    /// Text waits for the prompt: the thread of the terminal tells when it is ready.
    wants: Arc<AtomicBool>,
    /// The model watches the screen: only then does output wake the loop (SUB-2).
    watched: Arc<AtomicBool>,
    /// The looks of the thread of the looks that ended: a test counts them.
    #[cfg(test)]
    looks: Arc<AtomicUsize>,
    /// The gate of the looks of the thread of the looks: a test holds it.
    #[cfg(test)]
    gate: super::teller::Gate,
}

fn pty_size((rows, cols): (u16, u16)) -> PtySize {
    PtySize {
        rows,
        cols,
        pixel_width: 0,
        pixel_height: 0,
    }
}

fn nz(n: u16) -> NonZeroU16 {
    NonZeroU16::new(n.max(1)).unwrap_or(NonZeroU16::MIN)
}

impl Cli {
    /// Start `cmd`, then `id`, in `cwd`, on a screen of `size`, with the variables of the agents
    /// `env` (ENV-1). Claude Code gets the hooks, and Codex when its config trusts them; a tool
    /// without them has its state from the activity of its terminal (CODEXCLI-2, CODEXCLI-3,
    /// CODEXCLI-5).
    pub fn spawn(
        (cmd, env): (&Command, &BTreeMap<String, String>),
        resume: Resume,
        (cwd, dir): (&Path, &Path),
        (n, zid): (usize, usize),
        size: (u16, u16),
        wakes: (Arc<Notify>, Tell),
    ) -> std_io::Result<Cli> {
        fs::create_dir_all(dir)?;
        let state_file = dir.join(format!("{}.state", n + 1));
        let _ = fs::remove_file(&state_file);
        let messages = dir.join(format!("{}.messages", n + 1));
        let _ = fs::remove_file(&messages);
        let mut b = CommandBuilder::new(&cmd.program);
        env.iter().for_each(|(k, v)| b.env(k, v));
        if cmd.claude {
            claude_options(&mut b, dir, (n, zid), &state_file, &messages)?;
        }
        let codex = cmd.codex == Some(true);
        if codex {
            b.args(codex_hooks::args());
            b.env("ZENDO_STATE", &state_file);
            b.env("ZENDO_MESSAGES", &messages);
        }
        b.args(&cmd.args);
        b.arg(resume.id);
        b.args(resume.prompt);
        b.cwd(cwd);
        b.env("TERM", "xterm-256color");
        // The messages come from the hooks of Claude Code (CLIMSG-1); Codex tells only a new
        // conversation (FORK-22).
        let inbox = if codex {
            Some(Inbox::codex(messages))
        } else {
            cmd.claude.then(|| Inbox::new(messages))
        };
        let hooks = Hooks {
            state: state_file,
            inbox,
        };
        Cli::start(b, size, wakes, Some(hooks))
    }

    /// Start the shell `program` of a terminal in `cwd`, with the variables of the agents `env`
    /// (ENV-1) and with `home` as the home directory if it is given (TERM-12). The shell starts as it
    /// is: zendo gives it no startup file and no variable for its startup files (TERM-77).
    pub fn spawn_shell(
        (program, env): (&str, &BTreeMap<String, String>),
        cwd: &Path,
        home: Option<&Path>,
        size: (u16, u16),
        wakes: (Arc<Notify>, Tell),
    ) -> std_io::Result<Cli> {
        let mut b = CommandBuilder::new(program);
        agent_env_for_shell(&mut b, env);
        for_terminal(&mut b, cwd, home);
        Cli::start(b, size, wakes, None)
    }

    /// Start the program of `b` in a terminal of `size`: a session with `hooks`, a shell with
    /// none. Its threads wake the loop with `notify` for its screen, and tell its changes to `tell`.
    fn start(
        b: CommandBuilder,
        size: (u16, u16),
        (notify, tell): (Arc<Notify>, Tell),
        hooks: Option<Hooks>,
    ) -> std_io::Result<Cli> {
        let err = |e: anyhow::Error| std_io::Error::other(e.to_string());
        let pair = portable_pty::native_pty_system()
            .openpty(pty_size(size))
            .map_err(err)?;
        let child = pair.slave.spawn_command(b).map_err(err)?;
        drop(pair.slave);
        let parser = vt100::Parser::new_with_callbacks(
            nz(size.0),
            nz(size.1),
            SCROLLBACK,
            Replies::default(),
        );
        let screen: Screen = Arc::new(Shared {
            parser: Mutex::new(parser),
            waiting: Default::default(),
        });
        let (started, id, pid) = (Instant::now(), tell.id, child.process_id());
        let (last_output, watched, wants) = (
            Arc::new(Mutex::new(started)),
            Arc::default(),
            Arc::default(),
        );
        let state_file = hooks.as_ref().map(|hooks| hooks.state.clone());
        let teller = Teller::new(
            (state_file.is_none(), started),
            tell,
            hooks,
            pid,
            Arc::clone(&wants),
        );
        #[cfg(test)]
        let (looks, gate) = (teller.looks(), teller.gate());
        let threads = super::pty_io::start(
            pair.master.as_ref(),
            (screen.clone(), last_output.clone()),
            (notify, Arc::clone(&watched)),
            (child, teller),
        )?;
        Ok(Cli {
            id,
            pid,
            master: pair.master,
            threads,
            screen,
            last_output,
            state_file,
            wants,
            watched,
            #[cfg(test)]
            looks,
            #[cfg(test)]
            gate,
        })
    }

    /// The terminal among the ones that ran.
    pub fn id(&self) -> Id {
        self.id
    }

    /// Text waits for the prompt, or no more: the thread of the terminal tells when it is ready.
    pub fn want_ready(&self, on: bool) {
        self.wants.store(on, Ordering::SeqCst);
    }

    /// The model watches the screen of this program, or no more.
    pub fn watch(&self, on: bool) {
        self.watched.store(on, Ordering::Relaxed);
    }

    pub fn pid(&self) -> Option<u32> {
        self.pid
    }

    /// Whether a shell runs a command now, from a look at its terminal at this moment
    /// (`teller::runs_a_command`, TERM-18). None for the program of an agent session, and when the
    /// look tells nothing.
    pub fn busy_now(&self) -> Option<bool> {
        let shell = self.state_file.is_none();
        shell
            .then(|| super::teller::runs_a_command(self.foreground(), self.pid))
            .flatten()
    }

    /// The foreground process group of the terminal (`teller::foreground`).
    fn foreground(&self) -> Option<i32> {
        self.master_file().and_then(super::teller::foreground)
    }

    /// The file of the master of the terminal.
    fn master_file(&self) -> Option<BorrowedFd<'_>> {
        // SAFETY: `self.master` owns the file and keeps it open while the borrow of `self` lasts.
        self.master
            .as_raw_fd()
            .map(|raw| unsafe { BorrowedFd::borrow_raw(raw) })
    }

    /// Run `f` with the recorder of the results of the commands.
    pub fn with_recorder<T>(&self, f: impl FnOnce(&mut Recorder) -> T) -> T {
        f(&mut self.screen.lock().callbacks_mut().1)
    }

    /// The time of the last output of the program.
    pub fn last_output(&self) -> Instant {
        *self.last_output.lock().unwrap()
    }

    pub fn with_screen<T>(&self, f: impl FnOnce(&vt100::Screen) -> T) -> T {
        f(self.screen.lock().screen())
    }

    /// The text that the program printed, with the lines that left its screen.
    pub fn printed(&self) -> String {
        super::screen::printed(self.screen.lock().screen_mut())
    }

    /// The bytes go to the queue of the input of the program: the caller does not wait for the
    /// program to read them (S81-33).
    pub fn write(&self, bytes: &[u8]) {
        self.screen.lock().screen_mut().set_scrollback(0);
        self.with_recorder(|r| {
            let at = super::probe::since(&mut r.probe_start);
            r.probe.push(super::probe::Event::Write(at, bytes.to_vec()));
        });
        let _ = self.threads.input.send(bytes.to_vec());
    }

    pub fn scroll(&self, up: bool) {
        let mut p = self.screen.lock();
        let now = p.screen().scrollback();
        p.screen_mut()
            .set_scrollback(if up { now + 3 } else { now.saturating_sub(3) });
    }

    pub fn resize(&self, size: (u16, u16)) {
        let _ = self.master.resize(pty_size(size));
        self.screen.lock().set_size(nz(size.0), nz(size.1));
        self.with_recorder(|r| {
            let at = super::probe::since(&mut r.probe_start);
            r.probe.push(super::probe::Event::Resize(at, size.0, size.1));
        });
    }

    /// Probe of #216: `bytes` in two writes, the first `first` bytes now and the rest when the
    /// shell echoed the end of the first part.
    pub fn probe_split(&self, bytes: &[u8], first: usize) {
        let (head, rest) = bytes.split_at(first.min(bytes.len()));
        let tail = head[head.len().saturating_sub(6)..].to_vec();
        // A bracketed paste is echoed only at its end: two pastes, then.
        let (head, rest) = if bytes.starts_with(b"\x1b[200~") {
            ([head, b"\x1b[201~"].concat(), [b"\x1b[200~", rest].concat())
        } else {
            (head.to_vec(), rest.to_vec())
        };
        let (head, rest) = (&head[..], &rest[..]);
        let input = self.threads.input.clone();
        self.with_recorder(|r| r.probe_rest = Some((rest.to_vec(), tail, input)));
        self.write(head);
    }

    /// Stop the program: the thread that waits for it stops it, so the loop does not wait. What
    /// was stopped comes back for the end of the exit (S81-53).
    pub fn stop(self) -> super::stops::Stopped {
        // The group in the foreground before the stop changes it.
        let foreground = self.foreground();
        // A copy of the master: the end of the exit reads the foreground of the terminal again.
        let master = self
            .master_file()
            .and_then(|file| fcntl_dupfd_cloexec(file, 0).ok());
        let _ = self.threads.stop.send(());
        if let Some(state) = &self.state_file {
            let _ = fs::remove_file(state);
        }
        super::stops::Stopped {
            pid: self.pid,
            master,
            foreground,
            reaped: Arc::clone(&self.threads.reaped),
        }
    }

    /// A program of a test, `sh -c script`, in a terminal whose changes go nowhere.
    #[cfg(test)]
    pub(super) fn of_script(script: &str) -> Cli {
        let mut b = CommandBuilder::new("sh");
        b.args(["-c", script]);
        Cli::start(b, (24, 80), (Arc::default(), Tell::nowhere()), None)
            .expect("a program in a terminal")
    }
}

/// The options and the variables of Claude Code: the MCP server of this zendo session (SESSIONS-21),
/// and the hooks that report the state and the messages (CLIMSG-2).
fn claude_options(
    b: &mut CommandBuilder,
    dir: &Path,
    (n, zid): (usize, usize),
    state_file: &Path,
    messages: &Path,
) -> std_io::Result<()> {
    let settings = dir.join("hooks.json");
    fs::write(&settings, hooks::settings())?;
    // `--mcp-config` takes several files, so the option `--settings` must follow it, not a prompt.
    if let Some(exe) = exe::exe() {
        let mcp = dir.join(format!("{}.mcp.json", n + 1));
        // The server of the zendo session of the slot, the same as in the chat (SESSIONS-21).
        fs::write(&mcp, mcp::config_json(&exe, zid))?;
        b.arg("--mcp-config");
        b.arg(&mcp);
    }
    b.arg("--settings");
    b.arg(&settings);
    b.env("ZENDO_STATE", state_file);
    b.env("ZENDO_MESSAGES", messages);
    Ok(())
}

impl Cli {
    /// The flag of the threads of the terminal: each thread and the `Cli` hold it, so its count
    /// tells which of them are there still (S81-48).
    #[cfg(test)]
    pub(super) fn threads(&self) -> Weak<AtomicBool> {
        Arc::downgrade(&self.threads.alive)
    }

    /// The looks at the terminal that ended so far, with their changes sent.
    #[cfg(test)]
    pub(super) fn looks(&self) -> usize {
        self.looks.load(Ordering::SeqCst)
    }

    /// The gate of the looks at the terminal: while a test holds it, no look runs.
    #[cfg(test)]
    pub(super) fn gate(&self) -> super::teller::Gate {
        Arc::clone(&self.gate)
    }
}

/// The threads of the terminal end with it, also while its program runs on (S81-37).
impl Drop for Cli {
    fn drop(&mut self) {
        self.threads.alive.store(false, Ordering::SeqCst);
    }
}

#[cfg(test)]
#[path = "pty_tests.rs"]
mod tests;
