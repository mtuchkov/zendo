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
    /// Terminal `i` runs a command.
    pub fn busy(&self, i: usize) -> bool {
        self.cli(shell(i)).is_some_and(Cli::busy)
    }

    /// The terminal for a block: `F5` when it does not run a command, then the first `[>]` that
    /// does not, then a new `[>]`; `None` when all five run a command (TERM-1, TERM-4).
    pub fn free_terminal(&self) -> Option<usize> {
        let running = |i: usize| self.running(shell(i));
        (0..TERMINALS).filter(|i| *i == 0 || running(*i)).find(|i| !self.busy(*i)).or_else(|| (1..TERMINALS).find(|i| !running(*i)))
    }

    /// Start terminal `i` in `root`, if its shell does not run (TERM-12).
    pub fn open_shell(&mut self, i: usize, root: &Path) -> std::io::Result<()> {
        if self.running(shell(i)) {
            return Ok(());
        }
        let program = self.shell.clone().or_else(|| std::env::var("SHELL").ok().filter(|s| !s.is_empty())).unwrap_or_else(|| "/bin/sh".into());
        self.slots[shell(i)] = Some(Cli::spawn_shell((&program, &self.shell_env), root, self.home.as_deref(), self.pane_size, self.notify.clone())?);
        self.sizes[shell(i)] = self.pane_size;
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

    /// The text that waits for terminal `i`.
    pub fn pending(&self, i: usize) -> Option<&str> {
        self.pending[shell(i)].as_ref().map(|(t, _)| t.as_str())
    }

    /// A shell without marks whose command went in, printed, and is quiet and free again: the
    /// command ended (TERM-27).
    pub(super) fn free_shells(&mut self) {
        for c in self.slots[SESSIONS..SESSIONS + TERMINALS].iter().flatten() {
            let (busy, last) = (c.busy(), c.last_output());
            c.with_recorder(|r| r.poll_free(busy, last, std::time::Instant::now()));
        }
    }

    /// The user views terminal slot `n` (TERM-24).
    pub fn touch(&mut self, n: usize) {
        self.viewed.retain(|m| *m != n);
        self.viewed.insert(0, n);
    }

    /// The result of the last command of slot `n` (TERM-23).
    pub fn result(&self, n: usize) -> Option<super::output::Output> {
        self.cli(n).filter(|_| !super::agent(n)).and_then(|c| c.with_recorder(|r| r.result()))
    }

    /// The terminals with a result: the one viewed last first, then the others (TERM-24, TERM-28,
    /// TERM-29).
    pub fn results(&self) -> Vec<usize> {
        let rest = (SESSIONS..SESSIONS + TERMINALS).filter(|n| !self.viewed.contains(n));
        self.viewed.iter().copied().chain(rest).filter(|n| self.result(*n).is_some()).collect()
    }

    /// The slot of the terminal of the fork `zid`: its slot, else a free one; none when all are
    /// taken (FORK-20).
    pub fn fork_slot(&mut self, zid: usize, held: Option<usize>) -> Option<usize> {
        let first = SESSIONS + TERMINALS;
        // A slot that never had a fork first; a slot of a fork whose terminal ended only when none is
        // left, and never the slot that waits for the end of a turn (`held`).
        let ended = |k: &usize| self.slots[first + k].is_none() && Some(first + k) != held;
        let k = self.forks.iter().position(|f| *f == Some(zid)).or_else(|| self.forks.iter().position(Option::is_none)).or_else(|| (0..self.forks.len()).find(ended))?;
        self.forks[k] = Some(zid);
        Some(first + k)
    }

    /// The zendo session id of slot `n`: an agent session, or the fork of a fork slot.
    pub fn zendo_id(&self, n: usize) -> usize {
        n.checked_sub(SESSIONS + TERMINALS).and_then(|k| self.forks.get(k).copied().flatten()).unwrap_or(n)
    }

    /// The fork slot of the fork `zid` while its terminal runs.
    pub fn running_fork(&self, zid: usize) -> Option<usize> {
        let k = self.forks.iter().position(|f| *f == Some(zid))?;
        Some(SESSIONS + TERMINALS + k).filter(|n| self.running(*n))
    }
}

#[cfg(test)]
#[path = "shells_tests.rs"]
mod tests;
