//! The facts of the sessions, which the agent group gives on: the programs in the slots of the
//! terminals and their view, the board, the tabs of the second row and the questions for the names
//! (COMP-11). Only a message changes them.
use super::Sessions;
use crate::core::shared::SESSIONS;
use crate::core::shared::agent::Tab;
use crate::core::shared::board::{BoardWatch, SessionInfo};
use crate::core::shared::session::State;
use ratatui::Frame;
use ratatui::layout::Rect;
use std::path::PathBuf;
use std::time::Instant;

impl Sessions {
    /// The program of slot `n` runs.
    pub(in crate::core::agent) fn slot_runs(&self, n: usize) -> bool {
        self.cli.running(n)
    }

    /// The state of the Claude Code session of slot `n`.
    pub(in crate::core::agent) fn slot_state(&self, n: usize) -> Option<State> {
        self.cli.state(n)
    }

    /// The process of the program of slot `n`.
    pub(in crate::core::agent) fn slot_pid(&self, n: usize) -> Option<u32> {
        self.cli.pid(n)
    }

    /// The slot on the full screen.
    pub(in crate::core::agent) fn full_screen(&self) -> Option<usize> {
        self.cli.full_screen()
    }

    /// The terminal in the chat pane.
    pub(in crate::core::agent) fn pane_slot(&self) -> Option<usize> {
        self.cli.pane_slot()
    }

    /// The slots that show.
    pub(in crate::core::agent) fn shown_slots(&self) -> Vec<usize> {
        self.cli.shown()
    }

    /// The zendo session of slot `n`.
    pub(in crate::core::agent) fn zendo_id(&self, n: usize) -> usize {
        self.cli.zendo_id(n)
    }

    /// The slot that runs the fork `zid`.
    pub(in crate::core::agent) fn running_fork(&self, zid: usize) -> Option<usize> {
        self.cli.running_fork(zid)
    }

    /// The slot of the terminal of the fork `zid`.
    pub(in crate::core::agent) fn slot_of_fork(&self, zid: usize) -> Option<usize> {
        self.cli.slot_of_fork(zid)
    }

    /// The terminal for a block.
    pub(in crate::core::agent) fn free_terminal(&self) -> Option<usize> {
        self.cli.free_terminal()
    }

    /// Terminal `i` runs a command.
    pub(in crate::core::agent) fn terminal_busy(&self, i: usize) -> bool {
        self.cli.busy(i)
    }

    /// The slots with a result.
    pub(in crate::core::agent) fn terminal_results(&self) -> Vec<usize> {
        self.cli.results()
    }

    /// The result of slot `n` as text, with the name of its terminal.
    pub(in crate::core::agent) fn result_text(&self, n: usize, name: &str) -> Option<String> {
        self.cli.result_text(n, name)
    }

    /// The text on the screen of slot `n`.
    pub(in crate::core::agent) fn screen_text(&self, n: usize) -> String {
        self.cli.text(n)
    }

    /// The time when zendo started.
    pub(in crate::core::agent) fn born(&self) -> Option<Instant> {
        self.cli.born()
    }

    /// The quit waits for the facts of the terminals.
    pub(in crate::core::agent) fn quit_waits(&self) -> bool {
        self.cli.quit_waits()
    }

    /// The view of the screen of the program of slot `n` in `area`: the place of the cursor,
    /// when the program shows it there (SESSIONS-7, TERM-37).
    pub(in crate::core::agent) fn draw(
        &self,
        f: &mut Frame,
        n: usize,
        area: Rect,
    ) -> Option<(u16, u16)> {
        self.cli.draw(f, n, area)
    }

    /// The zendo sessions of this zendo: the agent sessions and their open forks (FORK-3,
    /// FORK-18).
    pub(in crate::core::agent) fn zendo_ids(&self) -> Vec<usize> {
        (0..SESSIONS).chain(self.sides.fork_ids()).collect()
    }

    /// The slot of the terminal that runs zendo session `id` now: of an agent session or of a
    /// fork (FORK-20).
    pub(in crate::core::agent) fn board_slot(&self, id: usize) -> Option<usize> {
        let n = if id < SESSIONS {
            Some(id)
        } else {
            self.cli.running_fork(id)
        };
        n.filter(|n| self.cli.running(*n))
    }

    /// The fuse of the board holds the deliveries to zendo session `n`.
    pub(in crate::core::agent) fn board_holds(&self, n: usize) -> bool {
        self.board.holds(n)
    }

    /// zendo has a message board.
    pub(in crate::core::agent) fn has_board(&self) -> bool {
        self.board.opened()
    }

    /// The watch of the board with the zendo sessions `sessions`.
    pub(in crate::core::agent) fn board_watch(
        &self,
        sessions: Vec<SessionInfo>,
    ) -> Option<BoardWatch> {
        self.board.watch(sessions)
    }

    /// The folder of the board.
    pub(in crate::core::agent) fn board_dir(&self) -> Option<PathBuf> {
        self.board.dir()
    }

    /// The repository on the board.
    pub(in crate::core::agent) fn board_repo(&self) -> String {
        self.board.repo()
    }

    /// The live posts of the board, each with whether its lease expired.
    pub(in crate::core::agent) fn board_posts(&self) -> Vec<bool> {
        self.board.posts()
    }

    /// The number of the posts of the recent history of the board.
    pub(in crate::core::agent) fn board_history(&self) -> usize {
        self.board.history()
    }

    /// The board holds the message `id`.
    pub(in crate::core::agent) fn board_has(&self, id: &str) -> bool {
        self.board.has(id)
    }

    /// The ids of the messages that zendo session `r` took.
    pub(in crate::core::agent) fn board_taken(&self, r: usize) -> Vec<String> {
        self.board.taken(r)
    }

    /// The tabs of agent session `s`.
    pub(in crate::core::agent) fn side_tabs(&self, s: usize) -> Vec<Tab> {
        self.sides.tabs(s)
    }

    /// The tab `key`.
    pub(in crate::core::agent) fn side_tab(&self, key: &str) -> Option<Tab> {
        self.sides.tab(key)
    }

    /// The key of the tab that shows in agent session `s`.
    pub(in crate::core::agent) fn side_shown(&self, s: usize) -> Option<String> {
        self.sides.shown(s).map(str::to_string)
    }

    /// The agent session of the tab `key`.
    pub(in crate::core::agent) fn side_session(&self, key: &str) -> Option<usize> {
        self.sides.session_of(key)
    }

    /// The zendo sessions of the tabs of forks.
    pub(in crate::core::agent) fn fork_tabs(&self) -> Vec<usize> {
        self.sides.fork_tabs()
    }

    /// The size of the conversation of Claude session `id` at the last question for its name
    /// (NAMES-10).
    pub(in crate::core::agent) fn name_asked(&self, id: &str) -> Option<usize> {
        self.names.asked_size(id)
    }

    /// The time at which the turn of Claude session `id`, which runs since `busy`, is long enough
    /// for the next question for its name (NAMES-10).
    pub(in crate::core::agent) fn name_next_at(&self, id: &str, busy: Instant) -> Option<Instant> {
        self.names.next_at(id, busy)
    }
}
