//! The terminals as the agent group publishes them (COMP-2, pattern 4 of
//! docs/guides/elm-refactoring.md): facts of the programs in the slots, which terminal shows where,
//! and the view of the screen of a program. A slot is an agent session, `shell(i)` for terminal
//! `i`, or the terminal of a fork after them.
use super::Agent;
use crate::core::shared::session::State;
use ratatui::Frame;
use ratatui::layout::Rect;
use std::time::Instant;

impl Agent {
    /// The program of slot `n` runs, as far as the terminals know.
    pub fn slot_runs(&self, n: usize) -> bool {
        self.sessions.slot_runs(n)
    }

    /// The state of the program of slot `n` while it runs (SESSIONS-14).
    pub fn slot_state(&self, n: usize) -> Option<State> {
        self.sessions.slot_state(n)
    }

    /// The process of the program of slot `n`, once the runtime told it.
    pub fn slot_pid(&self, n: usize) -> Option<u32> {
        self.sessions.slot_pid(n)
    }

    /// The slot on the full screen, while the session view is open (SESSIONS-7, TERM-38).
    pub fn full_screen(&self) -> Option<usize> {
        self.sessions.full_screen()
    }

    /// The terminal in the chat pane, in place of the transcript (TERM-37).
    pub fn pane_slot(&self) -> Option<usize> {
        self.sessions.pane_slot()
    }

    /// The slots whose screen shows and whose program runs: the full screen, then the chat pane
    /// (SUB-1).
    pub fn shown_slots(&self) -> Vec<usize> {
        self.sessions.shown_slots()
    }

    /// The zendo session of slot `n`: its agent session, or the fork of the slot (FORK-20).
    pub fn zendo_id(&self, n: usize) -> usize {
        self.sessions.zendo_id(n)
    }

    /// The slot of the terminal of the fork `zid` while it runs (FORK-20).
    pub fn running_fork(&self, zid: usize) -> Option<usize> {
        self.sessions.running_fork(zid)
    }

    /// The terminal that a block goes to; none when all run a command (TERM-1, TERM-4).
    pub fn free_terminal(&self) -> Option<usize> {
        self.sessions.free_terminal()
    }

    /// Terminal `i` runs a command (TERM-18).
    pub fn terminal_busy(&self, i: usize) -> bool {
        self.sessions.terminal_busy(i)
    }

    /// The slots of the terminals with a result, the one viewed last first (TERM-24, TERM-28).
    pub fn terminal_results(&self) -> Vec<usize> {
        self.sessions.terminal_results()
    }

    /// The result of slot `n` as text for the input, under the name `name` (TERM-24, TERM-33).
    pub fn result_text(&self, n: usize, name: &str) -> Option<String> {
        self.sessions.result_text(n, name)
    }

    /// The text on the screen of slot `n`, as its last snapshot has it.
    pub fn screen_text(&self, n: usize) -> String {
        self.sessions.screen_text(n)
    }

    /// When zendo started, for the spinners (VIEW-8).
    pub fn born(&self) -> Option<Instant> {
        self.sessions.born()
    }

    /// The quit waits for the facts of the terminals: it asked, and has not decided (TERM-18).
    pub fn quit_waits(&self) -> bool {
        self.sessions.quit_waits()
    }

    /// The view of the screen of the program of slot `n` in `area`: the place of the cursor,
    /// when the program shows it there (SESSIONS-7, TERM-37).
    pub fn draw(&self, f: &mut Frame, n: usize, area: Rect) -> Option<(u16, u16)> {
        self.sessions.draw(f, n, area)
    }
}

#[cfg(test)]
#[path = "terms_tests.rs"]
mod tests;
