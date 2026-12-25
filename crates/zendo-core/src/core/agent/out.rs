//! What the agent group and its chat input tell: the out-messages of the group to the root, and
//! the outs of the chat input to the caller of its message (COMP-3).
use super::processes::Said;
use super::{Cmd, Heard};
use crate::core::agent::background_work::{jobs, titles};
use crate::core::agent::chat_input::AtKey;
use crate::core::agent::transcript::ViewOut;
use crate::core::agent::{names, terms_io};
use crate::core::app::Outgoing;
use crate::core::shared::StepOutput;
use crate::core::shared::agent::Attachment;
use crate::core::shared::agent::api::Api;
use crate::core::shared::board;
use crate::core::shared::question::Question;
use crate::core::shared::session::Message;
use crate::core::shared::state::InputDraft;
use crate::core::shared::{Chip, Ticket};
use chrono::{DateTime, Local};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// What the chat input tells the caller of its message, each as the plain value that the caller
/// needs (COMP-3): the label that a chip got, the text, the next pick, what a key did in the file
/// suggestions, whether the slash commands or the date selector took the key, the question, the
/// message with its chips, the context, the files and images, and the text that a copy takes; and
/// what its edits tell: read the clipboard into the input, add a template, copy a text, send the
/// input, and the cursor goes below the last row.
#[derive(Debug)]
pub enum InputOut {
    Label(String),
    Text(String),
    Pick(usize),
    At(AtKey),
    Slash,
    Question(Question),
    Message(String, Vec<Chip>),
    Context(Option<String>),
    Attach(Vec<Attachment>),
    Copied(String),
    Took,
    Paste,
    Templates,
    Copy(String),
    Send,
    Below,
}

/// What the agent group tells the root.
#[derive(Debug)]
pub enum Out {
    /// A line for the status bar.
    Flash(String),
    /// What the transcript tells that the root does, each with the data of the root (COMP-3): keep
    /// the session of the thread `key` in the repository; send `out` to the agent now; the
    /// questions of the queue of the thread of a side chat go back into its input, and so do those
    /// of its first question that left (ASIDE-18); ask the agent to open the session of the thread;
    /// the Claude Code session of the thread answered; open the file of a step; the turn ended,
    /// and `next` goes on.
    KeepSession(String),
    Dispatch {
        key: String,
        out: Outgoing,
    },
    Queued {
        key: String,
        parts: Vec<String>,
    },
    Unsent {
        key: String,
        parts: Vec<String>,
    },
    OpenSession(String),
    CliAnswered(String),
    /// Open the file `place` of a step at its `line`, with the output that the step kept for a
    /// line past the end of the file (INTER-9, INTER-15).
    OpenStepFile {
        place: String,
        line: Option<u32>,
        output: Option<StepOutput>,
    },
    TurnEnded {
        key: String,
        stop: String,
        follows: bool,
        next: Option<Outgoing>,
    },
    /// The question that came to the thread `key` has the number `n` (RESP-1).
    Numbered {
        key: String,
        n: usize,
    },
    /// The turn of the question `n` of the thread `key` ended; none: a turn without a number.
    Answered {
        key: String,
        n: Option<usize>,
    },
    /// The questions `ns` of the thread `key` went back into the chat input: they do not run.
    Withdrawn {
        key: String,
        ns: Vec<usize>,
    },
    /// A held turn ended: the agent may have changed files.
    Reload,
    /// Start Claude Code for agent session `n`, with the prompt to continue after a stop
    /// (HANDOFF-5, HANDOFF-11).
    StartCli {
        n: usize,
        stopped: bool,
    },
    /// What the board tells the root (COMP-3): this zendo won the messages `msgs` for session
    /// `session` (BOARD-2); the fuse holds the messages of a session, which the user hears once
    /// (BOARD-37); a message that a watch printed, for the chat of session `session` (BOARD-21);
    /// a task without a target, whose chat asks which session takes it (BOARD-10); the posts for
    /// the next question of a session, which their caller reads (BOARD-17); and a command of the
    /// journal, which the root wraps in the order of the outs (COMP-6).
    BoardWon {
        session: usize,
        msgs: Vec<board::Msg>,
    },
    BoardHeld(usize),
    BoardWatched {
        session: usize,
        msg: board::Msg,
    },
    BoardAsk {
        request: u64,
        msg: board::Msg,
    },
    BoardContext(String),
    BoardCmd(Cmd),
    /// What the names and the titles tell the root.
    Names(names::Out),
    Titles(titles::Out),
    /// The user opens the chat panel: the root starts the agent and shows the view (PANES-15).
    OpenPanel,
    /// The transcript did nothing with a key: the root may (`key_transcript`).
    KeyUnused,
    /// What the choice of a terminal tells the root (COMP-3): show terminal `i` in the chat pane
    /// and start its shell (TERM-12, TERM-37), and then put the command into it
    /// (`terms_io::Msg::PutInto`); show the chat of agent session `n`, and then show slot `n` on the
    /// full screen when it runs (`terms_io::Msg::Full`); a line for the status bar, as it is.
    OpenTerminal(usize),
    ThenPut {
        i: usize,
        command: String,
        run: bool,
    },
    ShowSession(usize),
    ThenFull(usize),
    TermFlash(String),
    /// What the terminals tell the root, each with the data of the root (COMP-3): the Claude Code
    /// session of agent session `n` ended (SESSIONS-12); the turn or the command of slot `n` ended
    /// (ATTN-1); a message of the Claude Code session of agent session `n` (CLIMSG-1); the program
    /// of slot `n` did not start, with the error of the system (COMMAND-2).
    CliEnded(usize),
    CliFinished(usize),
    CliMessage(usize, Message),
    CliFailed {
        n: usize,
        error: String,
    },
    /// The answers to the quit and to the slot of a fork, which their callers read (TERM-18,
    /// FORK-20): the Claude Code sessions and the terminal commands that run at the answer of the
    /// terminals, none while it has not come; the slot of the terminal of the fork, none when all
    /// are taken.
    QuitReady(Option<usize>),
    /// The answer to the quit with sessions that run: they stop, because the quit came again within
    /// 5 s of the question; else the quit asked (SESSIONS-6, SESSIONS-19).
    QuitStops(bool),
    ForkSlot(Option<usize>),
    /// The answer to the mouse over a terminal, which its caller reads: the program took it, and
    /// has the mouse until the release after a press (TERM-43, TERM-47).
    MouseTaken {
        pressed: bool,
    },
    /// The answer to the mouse over a terminal, which its caller reads: a turn of the wheel over
    /// the program of slot `n` on the alternate screen, which goes as arrow keys (TERM-44).
    Wheel {
        n: usize,
        up: bool,
    },
    Jobs(jobs::Out),
    /// What the side chats tell that the root does or reads (COMP-3): a tab opened, the notices of
    /// a session, the first question of a tab that waits, the boundary of a fork, the session that
    /// forks again, the press that confirms; the answers about the checkouts of the forks, each
    /// for the action that waits for its ticket (TICKET-1); and the edit of a fork outside its
    /// worktree, a question for the user (FORK-10, ASK-2).
    SideOpened {
        key: String,
        input: usize,
    },
    SideTells(Vec<String>),
    SidePending(Box<Outgoing>),
    SideBoundary(String),
    SideRefork(String),
    SideAgain,
    /// The tabs that waited for the end of the turn of their thread: their first questions go now
    /// (FORK-13).
    SidesGo(Vec<String>),
    /// The group opened no side chat, or asked no number for a fork, for the reason that the user
    /// reads (ASIDE-6, FORK-9, ASIDE-22).
    SideRefused(&'static str),
    SideNumber {
        n: Option<usize>,
        ticket: u64,
    },
    SideDirty {
        dirty: Option<PathBuf>,
        ticket: u64,
    },
    SideOutside {
        key: String,
        request: u64,
        title: String,
        choices: Vec<(String, String)>,
    },
    SideFailed {
        ticket: u64,
    },
    /// What the chat input and its edits tell the caller of their message (COMP-3).
    Chat(InputOut),
    /// A line of the chip window of a chat input for the status bar, as it is.
    ChipFlash(String),
    /// The open of the file of a chip of the input of slot `session` with this ticket is old
    /// (TICKET-6, TICKET-7): the root cancels it in the order of the commands of the group.
    ChipCancel {
        session: usize,
        ticket: Ticket,
    },
    /// The files of the repository came for the `@` suggestions of the input of slot `session`:
    /// the root gives them to the input with the templates of the docs group (COMP-7).
    FilesListed {
        session: usize,
        files: Vec<PathBuf>,
    },
    /// What a text pasted into the chat names: the root puts it into the active input, and plays
    /// the input that waited for it (TEXT-18, CLAUDE-16).
    Dropped {
        text: String,
        files: Option<Vec<PathBuf>>,
    },
    /// The drafts of the chat inputs are due for their save.
    DraftsDue,
    /// The drafts of the chat inputs of the sessions, for the state (CLAUDE-45).
    Drafts(BTreeMap<usize, InputDraft>),
    /// A command of the link for the runtime, which the root wraps (COMP-6): it goes after the
    /// asks of the library.
    LinkAsk(Cmd),
    /// The light model of the key hints that the runtime found (REKEY-6).
    Hints(Option<Api>),
    /// The light model of the names changed: the model once zendo checked it, else whether zendo
    /// checks its login (NAMES-15, NAMES-21); the backups ask it (WRITE-20).
    Light {
        api: Option<Api>,
        checking: bool,
    },
    /// The answer of the light model for the name of agent session `n`, whose Claude session is
    /// `id`; empty after an error (NAMES-10).
    Named {
        n: usize,
        id: String,
        answer: String,
    },
    /// The answer of the light model for the title of the float that opened at `opened`, whose
    /// title of the agent was `old`; empty after an error (FLOAT-19).
    Titled {
        opened: DateTime<Local>,
        old: Option<String>,
        answer: String,
    },
    /// A command of the terminals for the runtime, which the root wraps (COMP-6): it goes after
    /// those of the link.
    TermsAsk(Cmd),
    /// A command of a child of the group for the runtime, which the root wraps (COMP-6).
    Ask(Cmd),
    /// What the background processes and the log of the agent tell the root.
    Processes(Said),
    /// What the group heard from the agent that the root does with the data of the root (COMP-3).
    Heard(Heard),
}

/// What the terminals say, as the out of the group that names its kind.
fn said_up(said: terms_io::Said) -> Out {
    use terms_io::Said;
    match said {
        Said::Ended(n) => Out::CliEnded(n),
        Said::Finished(n) => Out::CliFinished(n),
        Said::Message(n, message) => Out::CliMessage(n, message),
        Said::QuitReady(n) => Out::QuitReady(n),
        Said::QuitStops(stops) => Out::QuitStops(stops),
        Said::ForkSlot(n) => Out::ForkSlot(n),
        Said::MouseTaken { pressed } => Out::MouseTaken { pressed },
        Said::Wheel { n, up } => Out::Wheel { n, up },
        Said::Failed { n, error } => Out::CliFailed { n, error },
    }
}

/// What the view of the chat pane tells goes on to the root; a round of rows to lay stays in the
/// group (`view::view_msg`).
pub(super) fn view_said(o: ViewOut) -> Option<Out> {
    match o {
        ViewOut::Open => Some(Out::OpenPanel),
        ViewOut::Unused => Some(Out::KeyUnused),
        ViewOut::OpenStepFile {
            place,
            line,
            output,
        } => Some(Out::OpenStepFile {
            place,
            line,
            output,
        }),
        ViewOut::Settle { .. } | ViewOut::Step { .. } => None,
    }
}

/// What the terminals tell goes on to the root: what to show, and a command goes on as a command
/// of the group (COMP-3, COMP-6).
pub(super) fn term_io_said(o: terms_io::Out) -> Out {
    match o {
        terms_io::Out::Said(said) => said_up(said),
        terms_io::Out::Cmd(cmd) => Out::TermsAsk(Cmd::Term(cmd)),
        terms_io::Out::Open(i) => Out::OpenTerminal(i),
        terms_io::Out::Then { i, command, run } => Out::ThenPut { i, command, run },
        terms_io::Out::Session(n) => Out::ShowSession(n),
        terms_io::Out::ThenFull(n) => Out::ThenFull(n),
        terms_io::Out::Flash(text) => Out::TermFlash(text),
    }
}
