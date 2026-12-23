//! The terminals and their programs as a component (COMP-1, COMP-4; docs/zendo/sessions.md,
//! docs/zendo/terminal): open a Claude Code session or a shell, the keys, pastes and wheel turns
//! that go into them, their sizes, the news of the runtime, and the stop on quit. It works on the
//! model of the terminals, and so does the choice of a terminal (`choice`, a part of it, with the
//! messages and outs of the terminals); the commands
//! for the runtime go to the parent as outs, and the runtime answers with the `News` of the
//! terminals in the message of the parent (COMP-6).
mod choice;
mod draw;
mod input;
mod terminals;
use crate::core::shared::session;
use crate::core::shared::session::{Command, Message, Snap};
use ratatui::crossterm::event::{KeyEvent, KeyModifiers, MouseEventKind};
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

/// A message of the terminals: the programs in them, and the choice of the terminal that shows.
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
    /// A key for the program of slot `n`, in the mode of the cursor keys that its screen asks for
    /// (SESSIONS-9, TERM-13).
    Key {
        n: usize,
        key: KeyEvent,
    },
    /// The mouse over the slot on the full screen, else over the terminal in the chat pane: what
    /// it did, the keys held with it, how far it moved since the press of its button, and the cell
    /// under it in the screen of the program with the size of that screen (column, row, width,
    /// height), if it is over that screen. The terminals tell whether the program takes it
    /// (`Said::MouseTaken`, `Said::Wheel`; TERM-43, TERM-44, TERM-47).
    Mouse {
        kind: MouseEventKind,
        mods: KeyModifiers,
        moved: (i32, i32),
        over: Option<(u16, u16, u16, u16)>,
    },
    /// `lines` turns of the wheel over the program of slot `n` on the alternate screen, as arrow
    /// keys (TERM-44).
    Arrows {
        n: usize,
        up: bool,
        lines: usize,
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
    /// What the runtime told the terminals.
    News(News),
    /// Each tick: the turns and the commands that ended (ATTN-1).
    Finished,
    /// The quit decided: the next quit asks the runtime for the facts again.
    QuitOver,
    /// A step called off the quit that waits for the facts: their answer is for no quit.
    QuitOff,
    /// The quit decided with sessions that run: a quit within 5 s of the question stops them, the
    /// first one asks, at the time of the message (SESSIONS-6, SESSIONS-19).
    QuitAgain,
    /// The quit asks whether the terminals are known as they are now: with no session, or once
    /// the runtime told them; else the runtime is asked to tell them.
    CheckQuit,
    /// Stop each session.
    StopAll,
    /// `F5` without a block: the `F5` terminal; in a terminal, the next one that is open, in a
    /// ring (TERM-11, TERM-52).
    Next,
    /// `[+]`: a new `[>]` terminal (TERM-54).
    New,
    /// A command for the first terminal that does not run one (TERM-1, TERM-4, TERM-21).
    Put {
        command: String,
        run: bool,
    },
    /// Terminal `i` shows now: the command that waits for it goes into its shell.
    PutInto {
        i: usize,
        command: String,
        run: bool,
    },
    /// `alt-]` and `alt-[` in the chat pane: the next or the previous agent session or terminal
    /// that runs, in a ring; `session` is the agent session of the chat (TERM-41, TERM-49).
    StepInChat {
        forward: bool,
        session: usize,
    },
    /// `alt-]` and `alt-[` on the full screen: one that runs shows on the full screen; an agent
    /// session without Claude Code shows its chat (TERM-51).
    StepFull {
        forward: bool,
    },
    /// Slot `n` shows now: on the full screen when it runs.
    Full(usize),
    /// Leave the full screen of slot `n`; a terminal leaves the chat pane too (TERM-22, TERM-42).
    Leave(usize),
    /// The slot on the full screen, or none (SESSIONS-7, TERM-38).
    View(Option<usize>),
    /// The terminal in the chat pane, or none: the chat shows (TERM-37, SIDE-9).
    Pane(Option<usize>),
    /// The chat of agent session `n` shows, as `F6` to `F10` show it: a step of a test with no
    /// key (decision D3 of #188).
    Session(usize),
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

/// The terminals after the message at the time `now` (MSG-3): what they tell, and the commands for
/// their service.
pub fn update(t: &mut Terminals, msg: Msg, now: Instant) -> Vec<Out> {
    let mut asks = Vec::new();
    let mut outs = said(t, msg, now, &mut asks);
    outs.extend(asks.into_iter().map(Out::Cmd));
    outs
}

fn said(t: &mut Terminals, msg: Msg, now: Instant, asks: &mut Vec<TermCmd>) -> Vec<Out> {
    match msg {
        Msg::Open {
            n,
            command,
            id,
            prompt,
            root,
        } => t.open(n, &command, &id, prompt.as_deref(), &root, asks),
        Msg::OpenShell { i, root } => t.open_shell(i, &root, asks),
        Msg::ForkSlot { zid, held } => {
            return vec![Out::Said(Said::ForkSlot(t.fork_slot(zid, held)))];
        }
        Msg::Touch(n) => t.touch(n),
        Msg::Write { n, bytes } => t.write(n, &bytes, asks),
        Msg::Key { n, key } => t.key(n, &key, asks),
        Msg::Mouse {
            kind,
            mods,
            moved,
            over,
        } => {
            let mouse = input::Mouse {
                kind,
                mods,
                moved,
                over,
            };
            return t.mouse(&mouse, asks).into_iter().map(Out::Said).collect();
        }
        Msg::Arrows { n, up, lines } => t.arrows(n, up, lines, asks),
        Msg::Paste {
            n,
            text,
            soft,
            submit,
        } => t.paste(n, &text, soft, submit, asks),
        Msg::Scroll { n, up } => t.scroll(n, up, asks),
        Msg::Resize { rows, cols } => t.resize(rows, cols, asks),
        Msg::ResizePane { rows, cols } => t.resize_pane(rows, cols, asks),
        Msg::News(news) => return told(t, news).into_iter().map(Out::Said).collect(),
        Msg::Finished => {
            return t
                .finished()
                .into_iter()
                .map(|n| Out::Said(Said::Finished(n)))
                .collect();
        }
        Msg::QuitOver | Msg::QuitOff => t.forget_ask(),
        Msg::QuitAgain => return vec![Out::Said(Said::QuitStops(t.quit_again(now, asks)))],
        Msg::CheckQuit => return vec![Out::Said(Said::QuitReady(t.fresh_for_quit(asks)))],
        Msg::StopAll => t.stop_all(asks),
        Msg::Next => return t.next_terminal(),
        Msg::New => return t.new_terminal(),
        Msg::Put { command, run } => return t.put_command(command, run),
        Msg::PutInto { i, command, run } => t.put_into(i, &command, run, asks),
        Msg::StepInChat { forward, session } => return t.step_in_chat(forward, session),
        Msg::StepFull { forward } => return t.step_full(forward),
        Msg::Session(n) => return vec![Out::Session(n)],
        Msg::Full(n) => t.show_full(n),
        Msg::Leave(n) => t.leave(n),
        Msg::View(view) => t.view = view,
        Msg::Pane(pane) => t.pane = pane,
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
