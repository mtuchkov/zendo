//! The terminals of zendo (docs/zendo/terminal/terminal.md): the `F5` terminal and up to four `[>]`
//! terminals, each a shell in a terminal that zendo owns.
use super::*;

/// The terminals: `F5` and four `[>]` (TERM-3).
pub const TERMINALS: usize = 5;

/// The slot of terminal `i`: 0 is `F5`, 1 to 4 are `[>]`.
pub fn shell(i: usize) -> usize {
    SESSIONS + i
}

impl Sessions {
    /// Start terminal `i` in `root` on a screen of `size`, if its shell does not run (TERM-12).
    /// `program`: the shell (none: `$SHELL`, else `/bin/sh`) and the variables of the agents for
    /// it (ENV-5). `home`: the home directory of the shell; none: the one of the user.
    pub fn open_shell(&mut self, i: usize, root: &Path, program: (Option<String>, &std::collections::BTreeMap<String, String>), home: Option<&Path>, size: (u16, u16)) -> std::io::Result<()> {
        if self.running(shell(i)) {
            return Ok(());
        }
        let (program, env) = program;
        let program = program.or_else(|| std::env::var("SHELL").ok().filter(|s| !s.is_empty())).unwrap_or_else(|| "/bin/sh".into());
        self.slots[shell(i)] = Some(Cli::spawn_shell((&program, env), root, home, size, self.notify.clone())?);
        self.snapped[shell(i)] = None;
        Ok(())
    }

    /// Put `command` into the shell of terminal `i` when its prompt is ready; `run`: and press
    /// `enter` (TERM-1, TERM-21).
    pub fn put(&mut self, i: usize, command: &str, run: bool) {
        self.pending[shell(i)] = Some((command.to_string(), run));
        self.write_pending();
    }

    /// Write the text that waits for a shell whose prompt is ready.
    pub(super) fn write_pending(&mut self) {
        let ready: Vec<usize> = (0..self.slots.len()).filter(|n| self.pending[*n].is_some() && self.cli(*n).is_some_and(Cli::ready)).collect();
        for n in ready {
            let (Some((text, run)), Some(c)) = (self.pending[n].take(), self.slots[n].as_ref()) else { continue };
            let bracketed = c.with_screen(|s| s.bracketed_paste());
            let mut bytes = keys::paste(&crate::text::shell::for_shell(&text, bracketed), bracketed);
            if run {
                bytes.push(b'\r');
                c.with_recorder(|r| r.run(&text));
            }
            c.write(&bytes);
        }
    }

    /// A shell without marks whose command went in, printed, and is quiet and free again: the
    /// command ended (TERM-27).
    pub(super) fn free_shells(&mut self) {
        for c in self.slots[SESSIONS..].iter().flatten() {
            let (busy, last) = (c.busy(), c.last_output());
            c.with_recorder(|r| r.poll_free(busy, last, std::time::Instant::now()));
        }
    }
}
