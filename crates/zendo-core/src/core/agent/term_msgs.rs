//! What the root and the test driver tell the terminals, built by the sessions so that they
//! name no message of the terminals, a child of the sessions (COMP-2, COMP-5, step S6). A slot
//! `n` is an agent session, or `shell(i)` for terminal `i`.
use super::Msg;
use super::sessions;
use crate::core::shared::session::{Command, Mouse, TermKey};
use crate::keys::KeyEvent;
use std::path::PathBuf;

/// The programs in the terminals (docs/zendo/sessions.md, docs/zendo/terminal).
impl Msg {
    /// Start the Claude Code session of agent session `n` with `command`, resuming `id`; `prompt`:
    /// its first prompt (HANDOFF-5).
    pub fn term_open(
        n: usize,
        command: Command,
        id: String,
        prompt: Option<String>,
        root: PathBuf,
    ) -> Msg {
        Msg::Sessions(sessions::Msg::term_open(n, command, id, prompt, root))
    }

    /// Start the shell of terminal `i` in `root`, if it does not run.
    pub fn term_open_shell(i: usize, root: PathBuf) -> Msg {
        Msg::Sessions(sessions::Msg::term_open_shell(i, root))
    }

    /// The slot of the terminal of the fork `zid`: its own, else a free one, never `held`
    /// (FORK-20).
    pub fn term_fork_slot(zid: usize, held: Option<usize>) -> Msg {
        Msg::Sessions(sessions::Msg::term_fork_slot(zid, held))
    }

    /// Bytes for the program of slot `n`.
    pub fn term_write(n: usize, bytes: Vec<u8>) -> Msg {
        Msg::Sessions(sessions::Msg::term_write(n, bytes))
    }

    /// A key for the program of slot `n` (SESSIONS-9, TERM-13).
    pub fn term_key(n: usize, key: KeyEvent) -> Msg {
        Msg::Sessions(sessions::Msg::term_key(TermKey { n, key }))
    }

    /// The mouse over the slot on the full screen, else over the terminal in the chat pane; the
    /// terminals tell whether the program takes it (TERM-43, TERM-44, TERM-47).
    pub fn term_mouse(mouse: Mouse) -> Msg {
        Msg::Sessions(sessions::Msg::term_mouse(mouse))
    }

    /// `lines` turns of the wheel over the program of slot `n` on the alternate screen, as arrow
    /// keys (TERM-44).
    pub fn term_arrows(n: usize, up: bool, lines: usize) -> Msg {
        Msg::Sessions(sessions::Msg::term_arrows(n, up, lines))
    }

    /// A paste of `text` into slot `n`; `soft`: bracketed; `submit`: enter after it.
    pub fn term_paste(n: usize, text: String, soft: bool, submit: bool) -> Msg {
        Msg::Sessions(sessions::Msg::term_paste(n, text, soft, submit))
    }

    /// A turn of the wheel on slot `n`.
    pub fn term_scroll(n: usize, up: bool) -> Msg {
        Msg::Sessions(sessions::Msg::term_scroll(n, up))
    }

    /// The size of the full screen.
    pub fn term_resize(rows: u16, cols: u16) -> Msg {
        Msg::Sessions(sessions::Msg::term_resize(rows, cols))
    }

    /// The size of the terminal in the chat pane.
    pub fn term_resize_pane(rows: u16, cols: u16) -> Msg {
        Msg::Sessions(sessions::Msg::term_resize_pane(rows, cols))
    }

    /// Each tick: the turns and the commands that ended (ATTN-1).
    pub fn term_finished() -> Msg {
        Msg::Sessions(sessions::Msg::term_finished())
    }

    /// Stop each session.
    pub fn term_stop_all() -> Msg {
        Msg::Sessions(sessions::Msg::term_stop_all())
    }

    /// A command for the first terminal that does not run one; `run`: and press `enter` (TERM-1,
    /// TERM-4, TERM-21).
    pub fn term_put(command: String, run: bool) -> Msg {
        Msg::Sessions(sessions::Msg::term_put(command, run))
    }

    /// Terminal `i` shows now: the command that waits for it goes into its shell.
    pub fn term_put_into(i: usize, command: String, run: bool) -> Msg {
        Msg::Sessions(sessions::Msg::term_put_into(i, command, run))
    }
}

/// The quit with sessions that run (SESSIONS-6, SESSIONS-19).
impl Msg {
    /// The quit decided: the next quit asks the runtime for the facts again.
    pub fn term_quit_over() -> Msg {
        Msg::Sessions(sessions::Msg::term_quit_over())
    }

    /// A step called off the quit that waits for the facts: their answer is for no quit.
    pub fn term_quit_off() -> Msg {
        Msg::Sessions(sessions::Msg::term_quit_off())
    }

    /// The quit decided with sessions that run: a quit within 5 s of the question stops them.
    pub fn term_quit_again() -> Msg {
        Msg::Sessions(sessions::Msg::term_quit_again())
    }

    /// The quit asks whether the terminals are known as they are now.
    pub fn term_check_quit() -> Msg {
        Msg::Sessions(sessions::Msg::term_check_quit())
    }
}

/// The choice of the terminal that shows (TERM-11, TERM-37, TERM-38, TERM-41, TERM-51, TERM-52,
/// TERM-54).
impl Msg {
    /// `F5` without a block: the `F5` terminal; in a terminal, the next one that is open, in a
    /// ring (TERM-11, TERM-52).
    pub fn term_next() -> Msg {
        Msg::Sessions(sessions::Msg::term_next())
    }

    /// `[+]`: a new `[>]` terminal (TERM-54).
    pub fn term_new() -> Msg {
        Msg::Sessions(sessions::Msg::term_new())
    }

    /// `alt-]` and `alt-[` in the chat pane of agent session `session`: the next or the previous
    /// agent session or terminal that runs, in a ring (TERM-41, TERM-49).
    pub fn term_step_in_chat(forward: bool, session: usize) -> Msg {
        Msg::Sessions(sessions::Msg::term_step_in_chat(forward, session))
    }

    /// `alt-]` and `alt-[` on the full screen (TERM-51).
    pub fn term_step_full(forward: bool) -> Msg {
        Msg::Sessions(sessions::Msg::term_step_full(forward))
    }

    /// Slot `n` shows now: on the full screen when it runs.
    pub fn term_full(n: usize) -> Msg {
        Msg::Sessions(sessions::Msg::term_full(n))
    }

    /// Leave the full screen of slot `n`; a terminal leaves the chat pane too (TERM-22, TERM-42).
    pub fn term_leave(n: usize) -> Msg {
        Msg::Sessions(sessions::Msg::term_leave(n))
    }

    /// Slot `n` shows now: it is the one viewed last.
    pub fn term_touch(n: usize) -> Msg {
        Msg::Sessions(sessions::Msg::term_touch(n))
    }

    /// The slot on the full screen, or none (SESSIONS-7, TERM-38).
    pub fn term_view(n: Option<usize>) -> Msg {
        Msg::Sessions(sessions::Msg::term_view(n))
    }

    /// The terminal in the chat pane, or none: the chat shows (TERM-37, SIDE-9).
    pub fn term_pane(n: Option<usize>) -> Msg {
        Msg::Sessions(sessions::Msg::term_pane(n))
    }

    /// The chat of agent session `n` shows, as `F6` to `F10` show it: a step of a test with no
    /// key (decision D3 of #188).
    pub fn term_session(n: usize) -> Msg {
        Msg::Sessions(sessions::Msg::term_session(n))
    }
}
