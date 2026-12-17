//! The terminals and their programs as a component (COMP-1, COMP-4; docs/zendo/sessions.md,
//! docs/zendo/terminal): open a Claude Code session or a shell, the keys, pastes and wheel turns
//! that go into them, their sizes, the news of the runtime, and the stop on quit. It works on the
//! model of the terminals, as the choice of a terminal (`crate::core::terms`) does; the commands
//! for the runtime go to the parent as outs, and the runtime answers with the `News` of the
//! terminals in the message of the parent (COMP-6).
pub mod choice;
mod terminals;
use crate::core::shared::session;
use crate::core::shared::session::{Command, Message, Snap};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Instant;
pub use terminals::Terminals;

/// What the model asks of the service of the terminals. `n` is a slot: an agent session, or
/// `shell(i)` for terminal `i`. A size is rows, columns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TermCmd {
    /// Start the Claude Code session of agent session `n` with the session ID `id` and the
    /// first prompt `prompt`; `env`: the variables of the agents (ENV-1).
    /// `zid`: the zendo session of the slot, whose MCP server it gets (SESSIONS-21, FORK-20).
    Open {
        n: usize,
        zid: usize,
        command: Command,
        env: BTreeMap<String, String>,
        id: String,
        prompt: Option<String>,
        root: PathBuf,
        size: (u16, u16),
    },
    /// Start the shell of terminal `i`; `shell`: its program, `env`: the variables of the agents
    /// for a shell (ENV-5), `home`: its home directory.
    OpenShell {
        i: usize,
        root: PathBuf,
        shell: Option<String>,
        env: BTreeMap<String, String>,
        home: Option<PathBuf>,
        size: (u16, u16),
    },
    /// Input for the program of slot `n`.
    Write {
        n: usize,
        bytes: Vec<u8>,
    },
    /// Paste `text` into the program of slot `n`, bracketed where the program asks for it.
    /// `soft`: without bracketed paste a new line goes as alt-enter. `submit`: then enter.
    Paste {
        n: usize,
        text: String,
        soft: bool,
        submit: bool,
    },
    /// Put `command` into the shell of terminal `i` when its prompt is ready; `run`: and press
    /// `enter`.
    Put {
        i: usize,
        command: String,
        run: bool,
    },
    /// Scroll the screen of slot `n` through the lines that left it.
    Scroll {
        n: usize,
        up: bool,
    },
    Size {
        n: usize,
        size: (u16, u16),
    },
    /// Tell the facts of the terminals as they are now: the quit decides with them. The answer
    /// carries the `ticket` of the ask (TICKET-1).
    Tell {
        ticket: u64,
    },
    StopAll,
}

/// A message of the terminals.
#[derive(Clone, Debug)]
pub enum Msg {
    /// Start the Claude Code session of agent session `n` with `command`, resuming `id`; `prompt`:
    /// its first prompt (HANDOFF-5).
    Open {
        n: usize,
        command: Command,
        id: String,
        prompt: Option<String>,
        root: PathBuf,
    },
    /// Start the shell of terminal `i`, if it does not run.
    OpenShell {
        i: usize,
        root: PathBuf,
    },
    /// The slot of the terminal of the fork `zid`: its own, else a free one, never `held` (FORK-20).
    ForkSlot {
        zid: usize,
        held: Option<usize>,
    },
    /// Slot `n` shows now: it is the one viewed last.
    Touch(usize),
    /// Bytes for the program of slot `n`.
    Write {
        n: usize,
        bytes: Vec<u8>,
    },
    /// A paste into slot `n`; `soft`: bracketed; `submit`: enter after it.
    Paste {
        n: usize,
        text: String,
        soft: bool,
        submit: bool,
    },
    /// A turn of the wheel on slot `n`.
    Scroll {
        n: usize,
        up: bool,
    },
    /// The size of the full screen, and of the terminal in the chat pane.
    Resize {
        rows: u16,
        cols: u16,
    },
    ResizePane {
        rows: u16,
        cols: u16,
    },
    /// The press of a button in slot `n`, at its place, for a click; none: released.
    Pressed(Option<(usize, (u16, u16, u16, u16))>),
    /// What the runtime told the terminals.
    News(News),
    /// Each tick: the turns and the commands that ended (ATTN-1).
    Finished,
    /// The quit decided: the next quit asks the runtime for the facts again.
    QuitOver,
    /// A step called off the quit that waits for the facts: their answer is for no quit.
    QuitOff,
    /// The first quit asked whether to stop the sessions, at the time of the message.
    QuitAsked,
    /// The quit asks whether the terminals are known as they are now: with no session, or once
    /// the runtime told them; else the runtime is asked to tell them.
    CheckQuit,
    /// Stop each session.
    StopAll,
}

/// What the runtime tells the terminals (COMP-6).
#[derive(Clone, Debug)]
pub enum News {
    /// What is new in the terminals: their facts, the ones that ended, the turns and the commands
    /// that ended, and the messages of Claude Code.
    Terms(Box<session::News>),
    /// The answer to `TermCmd::Tell` with its `ticket`: the facts of the terminals with a look at
    /// each shell at the ask, and what else is new (TERM-18).
    Told {
        ticket: u64,
        news: Box<session::News>,
    },
    /// The screens of the terminals that changed.
    Screens(Vec<(usize, Snap)>),
    /// The program of slot `n` did not start, with the error of the system (COMMAND-2).
    Failed { n: usize, error: String },
}

/// The outs of the terminals: what they tell their parent, and their commands for the service of
/// the terminals, which the parent lifts (COMP-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    Said(Said),
    /// A command for the service of the terminals.
    Cmd(TermCmd),
}

/// What the terminals tell their parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Said {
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
    /// The answer to `ForkSlot`; none when all are taken.
    ForkSlot(Option<usize>),
    /// The program of slot `n` did not start, with the error of the system: the parent says so
    /// in the status bar (COMMAND-2, FAIL-1).
    Failed { n: usize, error: String },
}

/// The terminals after the message at the time `now` (MSG-3): what they tell, and the commands for
/// their service.
pub fn update(t: &mut Terminals, msg: Msg, now: Instant) -> Vec<Out> {
    let mut asks = Vec::new();
    let told = said(t, msg, now, &mut asks);
    let cmds = asks.into_iter().map(Out::Cmd);
    told.into_iter().map(Out::Said).chain(cmds).collect()
}

fn said(t: &mut Terminals, msg: Msg, now: Instant, asks: &mut Vec<TermCmd>) -> Vec<Said> {
    match msg {
        Msg::Open {
            n,
            command,
            id,
            prompt,
            root,
        } => t.open(n, &command, &id, prompt.as_deref(), &root, asks),
        Msg::OpenShell { i, root } => t.open_shell(i, &root, asks),
        Msg::ForkSlot { zid, held } => return vec![Said::ForkSlot(t.fork_slot(zid, held))],
        Msg::Touch(n) => t.touch(n),
        Msg::Write { n, bytes } => t.write(n, &bytes, asks),
        Msg::Paste {
            n,
            text,
            soft,
            submit,
        } => t.paste(n, &text, soft, submit, asks),
        Msg::Scroll { n, up } => t.scroll(n, up, asks),
        Msg::Resize { rows, cols } => t.resize(rows, cols, asks),
        Msg::ResizePane { rows, cols } => t.resize_pane(rows, cols, asks),
        Msg::Pressed(pressed) => t.pressed = pressed,
        Msg::News(news) => return told(t, news),
        Msg::Finished => return t.finished().into_iter().map(Said::Finished).collect(),
        Msg::QuitOver | Msg::QuitOff => t.forget_ask(),
        Msg::QuitAsked => t.quit_asked = Some(now),
        Msg::CheckQuit => return vec![Said::QuitReady(t.fresh_for_quit(asks))],
        Msg::StopAll => t.stop_all(asks),
    }
    Vec::new()
}

/// What the runtime told: the news of the terminals, and then the messages of the Claude Code
/// sessions and the sessions that ended, in the order of one tick (CLIMSG-1, SESSIONS-12), also as
/// the answer to the ask of the quit, which keeps the programs that run at it (TERM-18); the
/// screens that changed; a program that did not start (COMMAND-2).
fn told(t: &mut Terminals, news: News) -> Vec<Said> {
    let (ticket, news) = match news {
        News::Terms(news) => (None, news),
        News::Told { ticket, news } => (Some(ticket), news),
        News::Screens(snaps) => {
            t.screens(snaps);
            return Vec::new();
        }
        News::Failed { n, error } => {
            t.failed(n);
            return vec![Said::Failed { n, error }];
        }
    };
    t.news(*news);
    if let Some(ticket) = ticket {
        t.answered(ticket);
    }
    let messages = t.messages().into_iter().map(|(n, m)| Said::Message(n, m));
    messages
        .chain(t.tick().into_iter().map(Said::Ended))
        .collect()
}

#[cfg(test)]
#[path = "terms_io_tests.rs"]
mod tests;
