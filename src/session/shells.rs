//! The terminals of zendo (docs/zendo/terminal/terminal.md): the `F5` terminal and up to four `[>]`
//! terminals, each a shell in a terminal that zendo owns.
use super::{Cli, Path, Sessions};
use crate::text::shell as text_shell;
use crate::text::terminal;
use crate::text::terminal::shell;
use portable_pty::CommandBuilder;
use std::collections::BTreeMap;
use std::{env, io};

impl Sessions {
    /// Start terminal `i` in `root` on a screen of `size`, if its shell does not run (TERM-12).
    /// `program`: the shell (none: `$SHELL`, else `/bin/sh`) and the variables of the agents for
    /// it (ENV-5). `home`: the home directory of the shell; none: the one of the user.
    pub fn open_shell(
        &mut self,
        i: usize,
        root: &Path,
        program: (Option<String>, &BTreeMap<String, String>),
        home: Option<&Path>,
        size: (u16, u16),
    ) -> io::Result<()> {
        if self.running(shell(i)) {
            return Ok(());
        }
        let (program, env) = program;
        let program = program
            .or_else(|| env::var("SHELL").ok().filter(|s| !s.is_empty()))
            .unwrap_or_else(|| "/bin/sh".into());
        let cli = Cli::spawn_shell((&program, env), root, home, size, self.wakes())?;
        self.took(shell(i), cli);
        Ok(())
    }

    /// Put `command` into the shell of terminal `i` when its prompt is ready; `run`: and press
    /// `enter` (TERM-1, TERM-21). The thread of the terminal tells when the prompt is ready.
    pub fn put(&mut self, i: usize, command: &str, run: bool) {
        self.pending[shell(i)] = Some((command.to_string(), run));
        if let Some(c) = self.cli(shell(i)) {
            c.want_ready(true);
        }
    }

    /// The prompt of slot `n` is ready: the text that waits for it goes in.
    pub(super) fn write_pending(&mut self, n: usize) {
        self.cli(n).inspect(|c| c.want_ready(false));
        let (Some((text, run)), Some(c)) = (self.pending[n].take(), self.slots[n].as_ref()) else {
            return;
        };
        let bracketed = c.with_screen(|s| s.bracketed_paste());
        let sent = text_shell::for_shell(&text, bracketed);
        let mut bytes = terminal::paste(&sent, bracketed);
        if run {
            bytes.push(b'\r');
            c.with_recorder(|r| r.run(&text, &sent));
        }
        let (rows, cols, col) =
            c.with_screen(|s| (s.size().0.get(), s.size().1.get(), s.cursor_position().1));
        c.with_recorder(|r| {
            let at = super::probe::since(&mut r.probe_start);
            r.probe.push(super::probe::Event::Put(at, rows, cols, col));
        });
        let mode = super::probe::split();
        if run && mode > 0 {
            // The first write ends at the last column of the row of the prompt (mode 1), or one
            // character later (mode 2).
            let start = bytes
                .windows(sent.len().max(1))
                .position(|w| w == sent.as_bytes())
                .unwrap_or(0);
            let first = start + usize::from(cols.saturating_sub(col)) + mode - 1;
            c.probe_split(&bytes, first);
            return;
        }
        c.write(&bytes);
    }
}

/// The variables that select the startup files of a shell: zendo does not change them (TERM-77).
const STARTUP_FILES: [&str; 3] = ["ZDOTDIR", "ENV", "BASH_ENV"];

/// The variables of the agents for the shell of a terminal, so that an agent that the user starts
/// there gets them (ENV-1); without the ones of the startup files of the shell (TERM-77).
pub(super) fn agent_env_for_shell(b: &mut CommandBuilder, env: &BTreeMap<String, String>) {
    env.iter()
        .filter(|(k, _)| !STARTUP_FILES.contains(&k.as_str()))
        .for_each(|(k, v)| b.env(k, v));
}

/// The shell of a terminal in `cwd`, with `home` if it is given. The terminal of zendo is an xterm,
/// not a VTE terminal: without `VTE_VERSION`, `/etc/profile.d/vte.sh` adds no marks that a prompt of
/// the user can break (TERM-76).
pub(super) fn for_terminal(b: &mut CommandBuilder, cwd: &Path, home: Option<&Path>) {
    if let Some(home) = home {
        b.env("HOME", home);
    }
    b.cwd(cwd);
    b.env("TERM", "xterm-256color");
    b.env_remove("VTE_VERSION");
}
