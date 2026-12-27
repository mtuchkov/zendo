//! What the terminals tell their parent (docs/zendo/sessions.md, docs/zendo/terminal): base
//! types, so that the groups of the agent read them with no type of a child (ADR 0043, step S6).
use super::{Message, TermCmd};

/// The outs of the terminals: what they tell their parent, and their commands for the service of
/// the terminals, which the parent lifts (COMP-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TermOut {
    Said(TermSaid),
    /// A command for the service of the terminals.
    Cmd(TermCmd),
    /// Show terminal `i` in the chat pane, and start its shell (TERM-12, TERM-37).
    Open(usize),
    /// Then the command goes into it (`Msg::PutInto`).
    Then {
        i: usize,
        command: String,
        run: bool,
    },
    /// Show the chat of agent session `n`.
    Session(usize),
    /// Then slot `n` shows on the full screen when it runs (`Msg::Full`).
    ThenFull(usize),
    /// A line for the status bar.
    Flash(String),
}

/// What the terminals tell their parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TermSaid {
    /// The Claude Code session of agent session `n` ended (SESSIONS-12).
    Ended(usize),
    /// The turn or the command of slot `n` ended (ATTN-1).
    Finished(usize),
    /// A message of the Claude Code session of agent session `n` (CLIMSG-1).
    Message(usize, Message),
    /// The answer to `CheckQuit`: the Claude Code sessions and the terminal commands that run at
    /// the answer of the runtime, with which the quit decides (zero with no slot that runs); none
    /// while the answer has not come.
    QuitReady(Option<usize>),
    /// The answer to `QuitAgain`: the sessions stop, because the quit came again within 5 s of the
    /// question; else the quit asked.
    QuitStops(bool),
    /// The answer to `ForkSlot`; none when all are taken.
    ForkSlot(Option<usize>),
    /// The answer to `Mouse`: the program took the event; `pressed`: the press of a button, so the
    /// program has the mouse until the release (TERM-43, TERM-47). With no answer the program does
    /// not take the event.
    MouseTaken { pressed: bool },
    /// The answer to `Mouse`: a turn of the wheel over the program of slot `n` on the alternate
    /// screen that does not report the mouse, which goes as arrow keys (`Arrows`; TERM-44).
    Wheel { n: usize, up: bool },
    /// The program of slot `n` did not start, with the error of the system: the parent says so
    /// in the status bar (COMMAND-2, FAIL-1).
    Failed { n: usize, error: String },
}
