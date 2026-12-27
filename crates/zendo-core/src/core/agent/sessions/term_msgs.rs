//! The messages of the terminals that the agent group forwards for the root and the test driver,
//! built here so that the agent group names no message of the terminals, a child of the sessions
//! (COMP-2, COMP-5, step S6). Each one is written by hand: the search of the code sees a function
//! as an item, not one that a macro writes. A slot `n` is an agent session, or `shell(i)` for
//! terminal `i`.
use super::Msg;
use super::terms_io::Msg as Term;
use crate::core::shared::session::{Command, Mouse, TermKey};
use std::path::PathBuf;

/// The programs in the terminals (docs/zendo/sessions.md, docs/zendo/terminal).
impl Msg {
    /// Start the Claude Code session of agent session `n` with `command`, resuming `id`; `prompt`:
    /// its first prompt (HANDOFF-5).
    pub(in crate::core::agent) fn term_open(
        n: usize,
        command: Command,
        id: String,
        prompt: Option<String>,
        root: PathBuf,
    ) -> Msg {
        Msg::Terms(Term::Open {
            n,
            command,
            id,
            prompt,
            root,
        })
    }

    /// Start the shell of terminal `i` in `root`, if it does not run.
    pub(in crate::core::agent) fn term_open_shell(i: usize, root: PathBuf) -> Msg {
        Msg::Terms(Term::OpenShell { i, root })
    }

    /// The slot of the terminal of the fork `zid`: its own, else a free one, never `held`
    /// (FORK-20).
    pub(in crate::core::agent) fn term_fork_slot(zid: usize, held: Option<usize>) -> Msg {
        Msg::Terms(Term::ForkSlot { zid, held })
    }

    /// Bytes for the program of slot `n`.
    pub(in crate::core::agent) fn term_write(n: usize, bytes: Vec<u8>) -> Msg {
        Msg::Terms(Term::Write { n, bytes })
    }

    /// A key for the program of slot `n` (SESSIONS-9, TERM-13).
    pub(in crate::core::agent) fn term_key(key: TermKey) -> Msg {
        Msg::Terms(Term::Key(key))
    }

    /// The mouse over the slot on the full screen, else over the terminal in the chat pane; the
    /// terminals tell whether the program takes it (TERM-43, TERM-44, TERM-47).
    pub(in crate::core::agent) fn term_mouse(mouse: Mouse) -> Msg {
        Msg::Terms(Term::Mouse(mouse))
    }

    /// `lines` turns of the wheel over the program of slot `n` on the alternate screen, as arrow
    /// keys (TERM-44).
    pub(in crate::core::agent) fn term_arrows(n: usize, up: bool, lines: usize) -> Msg {
        Msg::Terms(Term::Arrows { n, up, lines })
    }

    /// A paste of `text` into slot `n`; `soft`: bracketed; `submit`: enter after it.
    pub(in crate::core::agent) fn term_paste(
        n: usize,
        text: String,
        soft: bool,
        submit: bool,
    ) -> Msg {
        Msg::Terms(Term::Paste {
            n,
            text,
            soft,
            submit,
        })
    }

    /// A turn of the wheel on slot `n`.
    pub(in crate::core::agent) fn term_scroll(n: usize, up: bool) -> Msg {
        Msg::Terms(Term::Scroll { n, up })
    }

    /// The size of the full screen.
    pub(in crate::core::agent) fn term_resize(rows: u16, cols: u16) -> Msg {
        Msg::Terms(Term::Resize { rows, cols })
    }

    /// The size of the terminal in the chat pane.
    pub(in crate::core::agent) fn term_resize_pane(rows: u16, cols: u16) -> Msg {
        Msg::Terms(Term::ResizePane { rows, cols })
    }

    /// Each tick: the turns and the commands that ended (ATTN-1).
    pub(in crate::core::agent) fn term_finished() -> Msg {
        Msg::Terms(Term::Finished)
    }

    /// Stop each session.
    pub(in crate::core::agent) fn term_stop_all() -> Msg {
        Msg::Terms(Term::StopAll)
    }

    /// A command for the first terminal that does not run one; `run`: and press `enter` (TERM-1,
    /// TERM-4, TERM-21).
    pub(in crate::core::agent) fn term_put(command: String, run: bool) -> Msg {
        Msg::Terms(Term::Put { command, run })
    }

    /// Terminal `i` shows now: the command that waits for it goes into its shell.
    pub(in crate::core::agent) fn term_put_into(i: usize, command: String, run: bool) -> Msg {
        Msg::Terms(Term::PutInto { i, command, run })
    }
}

/// The quit with sessions that run (SESSIONS-6, SESSIONS-19).
impl Msg {
    /// The quit decided: the next quit asks the runtime for the facts again.
    pub(in crate::core::agent) fn term_quit_over() -> Msg {
        Msg::Terms(Term::QuitOver)
    }

    /// A step called off the quit that waits for the facts: their answer is for no quit.
    pub(in crate::core::agent) fn term_quit_off() -> Msg {
        Msg::Terms(Term::QuitOff)
    }

    /// The quit decided with sessions that run: a quit within 5 s of the question stops them.
    pub(in crate::core::agent) fn term_quit_again() -> Msg {
        Msg::Terms(Term::QuitAgain)
    }

    /// The quit asks whether the terminals are known as they are now.
    pub(in crate::core::agent) fn term_check_quit() -> Msg {
        Msg::Terms(Term::CheckQuit)
    }
}

/// The choice of the terminal that shows (TERM-11, TERM-37, TERM-38, TERM-41, TERM-51, TERM-52,
/// TERM-54).
impl Msg {
    /// `F5` without a block: the `F5` terminal; in a terminal, the next one that is open, in a
    /// ring (TERM-11, TERM-52).
    pub(in crate::core::agent) fn term_next() -> Msg {
        Msg::Terms(Term::Next)
    }

    /// `[+]`: a new `[>]` terminal (TERM-54).
    pub(in crate::core::agent) fn term_new() -> Msg {
        Msg::Terms(Term::New)
    }

    /// `alt-]` and `alt-[` in the chat pane of agent session `session`: the next or the previous
    /// agent session or terminal that runs, in a ring (TERM-41, TERM-49).
    pub(in crate::core::agent) fn term_step_in_chat(forward: bool, session: usize) -> Msg {
        Msg::Terms(Term::StepInChat { forward, session })
    }

    /// `alt-]` and `alt-[` on the full screen (TERM-51).
    pub(in crate::core::agent) fn term_step_full(forward: bool) -> Msg {
        Msg::Terms(Term::StepFull { forward })
    }

    /// Slot `n` shows now: on the full screen when it runs.
    pub(in crate::core::agent) fn term_full(n: usize) -> Msg {
        Msg::Terms(Term::Full(n))
    }

    /// Leave the full screen of slot `n`; a terminal leaves the chat pane too (TERM-22, TERM-42).
    pub(in crate::core::agent) fn term_leave(n: usize) -> Msg {
        Msg::Terms(Term::Leave(n))
    }

    /// Slot `n` shows now: it is the one viewed last.
    pub(in crate::core::agent) fn term_touch(n: usize) -> Msg {
        Msg::Terms(Term::Touch(n))
    }

    /// The slot on the full screen, or none (SESSIONS-7, TERM-38).
    pub(in crate::core::agent) fn term_view(n: Option<usize>) -> Msg {
        Msg::Terms(Term::View(n))
    }

    /// The terminal in the chat pane, or none: the chat shows (TERM-37, SIDE-9).
    pub(in crate::core::agent) fn term_pane(n: Option<usize>) -> Msg {
        Msg::Terms(Term::Pane(n))
    }

    /// The chat of agent session `n` shows, as `F6` to `F10` show it: a step of a test with no
    /// key (decision D3 of #188).
    pub(in crate::core::agent) fn term_session(n: usize) -> Msg {
        Msg::Terms(Term::Session(n))
    }
}
