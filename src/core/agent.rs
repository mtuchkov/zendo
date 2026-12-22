//! The agent group, the parent of the components that talk with the agent (COMP-1, COMP-8,
//! COMP-10): the link to the agent process, the chat threads, the terminals of Claude Code, the
//! chat inputs, the message board, the waiting view, and the names, titles and names of pasted
//! images that the name model writes. They send each other out-messages, so they have one parent
//! below the root.
mod cmd;
mod event;
mod input;
mod lift;
mod reads;
mod start;
mod terms;
mod view;
mod wrap;
pub use cmd::Cmd;
pub use event::Heard;
pub use start::Start;

use crate::core::app::{BoardLink, ChatView, Hold, Outgoing, Threads, ViewMsg, ViewOut};
use crate::core::terms_io::Terminals;
use crate::core::shared::agent;
use crate::core::shared::agent::api::Api;
use crate::core::shared::session::Message;
use crate::core::{app, board_link, hold, images, jobs, link, names, side_chats, terms_io, titles, transcript};
use crate::core::images::ImageNames;
use crate::core::link::AgentLink;
use crate::core::chat_input::{AtKey, ChatPane, ComposerMsg, EditMsg, window};
use crate::core::chat_input::Msg as ChatMsg;
use crate::core::shared::agent::Attachment;
use crate::core::shared::question::Question;
use crate::core::shared::{At, Chip, Ticket};
use crate::core::jobs::Jobs;
use crate::core::side_chats::SideChats;
use crate::core::titles::Titles;
use chrono::{DateTime, Local};
use crate::core::shared::state::InputDraft;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// The models of the agent group.
#[derive(Default)]
pub struct Agent {
    /// The connection to the agent, and the questions for the names of sessions and images.
    link: AgentLink,
    /// The pasted images that the name model names (CLAUDE-37).
    images: ImageNames,
    /// The chat threads: their items, turns and queues.
    threads: Threads,
    /// The view of the chat pane: shown, the pinned thread, the transcript cursor, the scroll.
    view: ChatView,
    /// The Claude Code sessions of the agent sessions, in terminals that zendo owns.
    cli: Terminals,
    /// The chat input of each agent session: what goes into its next question (ADR 0011).
    chat: ChatPane,
    /// The message board between the sessions (BOARD, ADR 0021); none without a folder.
    board: BoardLink,
    /// `ctrl-o` while the chat answers: the session view waits for the end of the turn (HANDOFF-1).
    hold: Option<Hold>,
    /// The questions for the names of the agent sessions (NAMES-10).
    names: names::Names,
    /// The closed floats and the questions for their titles (FLOAT-19).
    titles: Titles,
    /// The job of the agent in the background, and the recaps, reviews and metadata that wait.
    jobs: Jobs,
    /// The side chats and the forks of the agent sessions, the second row of tabs (ASIDE, FORK).
    sides: SideChats,
    /// The root of the repository: the files that the agent names are from it (ACT-6), and the
    /// worktrees of the forks are in it (FORK-10).
    root: PathBuf,
}

/// A message of the agent group: the message of one child (COMP-5).
#[derive(Debug)]
pub enum Msg {
    Link(link::Msg),
    Images(images::Msg),
    Transcript(transcript::Msg),
    Hold(hold::Msg),
    Board(board_link::Msg),
    /// A message of the terminals: the programs in them, and the choice of the terminal that shows.
    Terms(terms_io::Msg),
    Names(names::Msg),
    Titles(titles::Msg),
    View(ViewMsg),
    Jobs(jobs::Msg),
    Sides(side_chats::Msg),
    /// A message of the chat inputs: the drafts, and the changes, the edits and the chip window of
    /// the input of an agent session.
    Chat(ChatMsg),
    /// An event of the agent process, which the group gives to the child that owns it (ACT-2).
    Event(agent::Event),
    /// The question of the thread `key` did not go to the agent: the write of a note that it
    /// reads failed, for the reason `why`, which names the note (COMMAND-7).
    QuestionNotSent { key: String, why: String },
}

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
    Dispatch { key: String, out: Outgoing },
    Queued { key: String, parts: Vec<String> },
    Unsent { key: String, parts: Vec<String> },
    OpenSession(String),
    CliAnswered(String),
    OpenStepFile { place: String, line: Option<u32> },
    TurnEnded { key: String, stop: String, follows: bool, next: Option<Outgoing> },
    /// A held turn ended: the agent may have changed files.
    Reload,
    /// Start Claude Code for agent session `n`, with the prompt to continue after a stop
    /// (HANDOFF-5, HANDOFF-11).
    StartCli { n: usize, stopped: bool },
    /// What the board, the names and the titles tell the root.
    Board(board_link::Out),
    Names(names::Out),
    Titles(titles::Out),
    View(ViewOut),
    /// What the choice of a terminal tells the root (COMP-3): show terminal `i` in the chat pane
    /// and start its shell (TERM-12, TERM-37), and then put the command into it
    /// (`terms_io::Msg::PutInto`); show the chat of agent session `n`, and then show slot `n` on the
    /// full screen when it runs (`terms_io::Msg::Full`); a line for the status bar, as it is.
    OpenTerminal(usize),
    ThenPut { i: usize, command: String, run: bool },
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
    CliFailed { n: usize, error: String },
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
    MouseTaken { pressed: bool },
    /// The answer to the mouse over a terminal, which its caller reads: a turn of the wheel over
    /// the program of slot `n` on the alternate screen, which goes as arrow keys (TERM-44).
    Wheel { n: usize, up: bool },
    Jobs(jobs::Out),
    /// What the side chats tell that the root does or reads (COMP-3): a tab opened, the notices of
    /// a session, the first question of a tab that waits, the boundary of a fork, the session that
    /// forks again, the press that confirms; the answers about the checkouts of the forks, each
    /// for the action that waits for its ticket (TICKET-1); and the edit of a fork outside its
    /// worktree, a question for the user (FORK-10, ASK-2).
    SideOpened { key: String, input: usize },
    SideTells(Vec<String>),
    SidePending(Box<Outgoing>),
    SideBoundary(String),
    SideRefork(String),
    SideAgain,
    SideNumber { n: Option<usize>, ticket: u64 },
    SideDirty { dirty: Option<PathBuf>, ticket: u64 },
    SideOutside { key: String, request: u64, title: String, choices: Vec<(String, String)> },
    SideFailed { ticket: u64 },
    /// What the chat input and its edits tell the caller of their message (COMP-3).
    Chat(InputOut),
    /// A line of the chip window of a chat input for the status bar, as it is.
    ChipFlash(String),
    /// The open of the file of a chip of the input of slot `session` with this ticket is old
    /// (TICKET-6, TICKET-7): the root cancels it in the order of the commands of the group.
    ChipCancel { session: usize, ticket: Ticket },
    /// The files of the repository came for the `@` suggestions of the input of slot `session`:
    /// the root gives them to the input with the templates of the docs group (COMP-7).
    FilesListed { session: usize, files: Vec<PathBuf> },
    /// What a text pasted into the chat names: the root puts it into the active input, and plays
    /// the input that waited for it (TEXT-18, CLAUDE-16).
    Dropped { text: String, files: Option<Vec<PathBuf>> },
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
    Light { api: Option<Api>, checking: bool },
    /// No light model answers: the link did not ask `question`, whose words were `prompt`; the
    /// root asks in a throwaway session (NAMES-15, NAMES-16).
    Unasked { question: link::Question, prompt: String },
    /// The answer of the light model for the name of agent session `n`, whose Claude session is
    /// `id`; empty after an error (NAMES-10).
    Named { n: usize, id: String, answer: String },
    /// The answer of the light model for the title of the float that opened at `opened`, whose
    /// title of the agent was `old`; empty after an error (FLOAT-19).
    Titled { opened: DateTime<Local>, old: Option<String>, answer: String },
    /// A command of the terminals for the runtime, which the root wraps (COMP-6): it goes after
    /// those of the link.
    TermsAsk(Cmd),
    /// A command of a child of the group for the runtime, which the root wraps (COMP-6).
    Ask(Cmd),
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

/// What the terminals tell goes on to the root: what to show, and a command goes on as a command
/// of the group (COMP-3, COMP-6).
fn term_io_said(o: terms_io::Out) -> Out {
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

/// The group has one carrier of the message of the chat input, `Msg::Chat` (COMP-5). These three
/// build it for the input of agent session `session` and replace the old variants `Input`, `Edit`
/// and `Window` one for one.
impl Msg {
    /// A message of the chat input of agent session `session`: its changes.
    pub fn input(session: usize, msg: ComposerMsg) -> Msg {
        Msg::Chat(ChatMsg::Input { session, msg })
    }

    /// A message of the edits of the chat input of agent session `session`.
    pub fn edit(session: usize, msg: EditMsg) -> Msg {
        Msg::Chat(ChatMsg::Edit { session, msg })
    }

    /// A message of the chip window of the chat input of agent session `session`.
    pub fn window(session: usize, msg: window::Msg) -> Msg {
        Msg::Chat(ChatMsg::Window { session, msg })
    }
}

impl Agent {
    /// The agent group of a run: its terminals and its link are built from `start` (COMP-1).
    pub fn of(start: Start) -> Agent {
        let Start { name_model, naming_off, root, at, env, shell_env, programs } = start;
        let cli = Terminals::of_run(at, env, shell_env).with_programs(programs);
        Agent { link: AgentLink::with_name_model(name_model, naming_off), cli, root, ..Agent::default() }
    }

    /// The threads, for a unit test that builds a thread with chosen items; not in the program.
    #[cfg(test)]
    pub(crate) fn threads_mut(&mut self) -> &mut Threads {
        &mut self.threads
    }

    /// The board, for the world of a test that no message makes yet: the turns in a row that
    /// the board started (plan S13a, step 3).
    pub fn board_mut(&mut self) -> &mut BoardLink {
        &mut self.board
    }

    /// The message goes to its child; the out-messages that one child gives another stay in the
    /// group (COMP-7, COMP-8), the others go to the root. `at`: the time of the message (MSG-3).
    pub fn update(&mut self, msg: Msg, at: At) -> Vec<Out> {
        let mut out = Vec::new();
        self.route(msg, at, &mut out);
        out
    }

    fn route(&mut self, msg: Msg, at: At, out: &mut Vec<Out>) {
        match msg {
            Msg::Link(msg) => self.link.update(msg, at.instant).into_iter().for_each(|o| self.link_said(o, at, out)),
            Msg::Images(msg) => self.images.update(msg).into_iter().for_each(|o| self.image_said(o, at, out)),
            Msg::Transcript(msg) => {
                view::before_event(&mut self.view, &self.threads, &msg);
                transcript::update(&mut self.threads, msg, at).into_iter().for_each(|o| lift::transcript_said(self, o, at, out));
            }
            Msg::Hold(msg) => {
                let outs = hold::update(&mut self.hold, msg);
                self.hold_said(outs, at, out);
            }
            Msg::Board(msg) => out.extend(self.board.update(msg).into_iter().map(Out::Board)),
            Msg::Names(msg) => out.extend(self.names.update(msg).into_iter().map(Out::Names)),
            Msg::Titles(msg) => out.extend(self.titles.update(msg).into_iter().map(Out::Titles)),
            Msg::View(msg) => {
                let (said, told) = view::view_msg(&mut self.view, &mut self.threads, msg, at);
                told.into_iter().for_each(|o| lift::transcript_said(self, o, at, out));
                out.extend(said.into_iter().map(Out::View));
            }
            Msg::Chat(msg) => self.chat_msg(msg, at, out),
            Msg::Jobs(msg) => self.jobs.update(msg, at).into_iter().for_each(|o| self.job_said(o, at, out)),
            Msg::Sides(msg) => lift::sides_msg(self, msg, at, out),
            // The root takes the messages of Claude Code and the ends in their order: a new Claude
            // session needs the sessions that the repository keeps (NAMES-4, SESSIONS-13).
            // The root opens a terminal before its command goes in: the order stays with the root.
            Msg::Terms(msg) => out.extend(terms_io::update(&mut self.cli, msg, at.instant).into_iter().map(term_io_said)),
            Msg::Event(e) => event::event(self, e, at, out),
            // The root says so in the thread and ends its turn between the reads of the thread: it
            // writes the error with the name of the profile, and the end of a turn moves the forks
            // and the editor (COMMAND-7).
            Msg::QuestionNotSent { key, why } => out.push(Out::Heard(Heard::NotSent { key, why })),
        }
    }

    /// A message of the chat pane: what the inputs tell goes to the root, and a command of
    /// theirs goes up as a command of the group (COMP-6).
    fn chat_msg(&mut self, msg: ChatMsg, at: At, out: &mut Vec<Out>) {
        out.extend(self.chat.update(msg, at).into_iter().filter_map(lift::chat_said));
    }

    /// The throwaway session of a job that the jobs gave back goes at the agent; the root routes
    /// its answer.
    fn job_said(&mut self, o: jobs::Out, at: At, out: &mut Vec<Out>) {
        if let jobs::Out::Ended { key } = &o {
            self.route(Msg::Link(link::Msg::Send(agent::Cmd::Forget { key: key.clone() })), at, out);
        }
        out.push(Out::Jobs(o));
    }

    /// What the link tells: a command goes up as a command of the group, the search for the light
    /// models with the commands of the root (COMP-6); the answer for the name of a pasted image goes
    /// to the image names (CLAUDE-37).
    fn link_said(&mut self, o: link::Out, at: At, out: &mut Vec<Out>) {
        match o {
            link::Out::Flash(text) => out.push(Out::Flash(text)),
            link::Out::Cmd(cmd) => out.push(Out::LinkAsk(Cmd::Link(cmd))),
            link::Out::Find(find) => out.push(Out::Ask(Cmd::Link(link::Cmd::FindApi(find)))),
            link::Out::Hints(api) => out.push(Out::Hints(api)),
            link::Out::Light { api, checking } => out.push(Out::Light { api, checking }),
            // The image names ask the light model only while one answers: an image that it did
            // not ask gets no name, as with no way to ask (CLAUDE-37).
            link::Out::Unasked { question: link::Question::Image(_), .. } => {}
            link::Out::Unasked { question, prompt } => out.push(Out::Unasked { question, prompt }),
            link::Out::Named { n, id, answer } => out.push(Out::Named { n, id, answer }),
            link::Out::Titled { opened, old, answer } => out.push(Out::Titled { opened, old, answer }),
            link::Out::ImageAnswer { path, answer } => self.route(Msg::Images(images::Msg::Answer { path, answer }), at, out),
            // The jobs start a recap only while the agent is up (WORK-9).
            link::Out::Up(up) => self.route(Msg::Jobs(jobs::Msg::AgentUp(up)), at, out),
        }
    }

    /// What the image names tell: the link asks the light model or a throwaway session of the
    /// agent, where it sets the name model first (NAMES-12), and forgets the session; a name labels
    /// the chip of the image in the chat input (CLAUDE-37 to CLAUDE-39).
    fn image_said(&mut self, o: images::Out, at: At, out: &mut Vec<Out>) {
        use crate::core::shared::agent::{Attachment, Cmd};
        use crate::core::images::{IMAGE_PROMPT, Out as Images};
        let send = |cmd| Msg::Link(link::Msg::Send(cmd));
        match o {
            Images::AskApi(path) => {
                let question = link::Question::Image(path.clone());
                self.route(Msg::Link(link::Msg::AskApi { question, prompt: IMAGE_PROMPT.into(), image: Some(path) }), at, out);
            }
            Images::Ask { key, path } => {
                let attach = vec![Attachment::Image(path)];
                self.route(Msg::Link(link::Msg::Throwaway { key, text: IMAGE_PROMPT.into(), attach }), at, out);
            }
            Images::Forget(key) => self.route(send(Cmd::Forget { key }), at, out),
            Images::Named { path, name } => self.chat_msg(ChatMsg::LabelImage { path, name }, at, out),
        }
    }

    fn hold_said(&mut self, outs: Vec<hold::Out>, at: At, out: &mut Vec<Out>) {
        use crate::core::hold::Out as H;
        use crate::core::transcript::Msg as T;
        let mut late = false;
        for o in outs {
            match o {
                H::Cancel(n) => self.route(Msg::Link(link::Msg::Send(agent::Cmd::Cancel { key: self.key_of_slot(n) })), at, out),
                H::Late(n) => {
                    self.route(Msg::Transcript(T::Late { key: self.key_of_slot(n) }), at, out);
                    late = true;
                }
                // The queued questions go to the chat input first (HANDOFF-11).
                H::Start { n, stopped } => {
                    self.route(Msg::Transcript(T::TakeQueue(self.key_of_slot(n))), at, out);
                    out.push(Out::StartCli { n, stopped });
                }
            }
        }
        // After the start of Claude Code: this message stays (HANDOFF-6).
        if late {
            out.push(Out::Flash("the turn did not stop within 5 s: {cli} started anyway".into()));
        }
    }
}

impl Agent {
    /// The key of the thread of slot `n` of the terminals: an agent session or a fork (FORK-20).
    fn key_of_slot(&self, n: usize) -> String {
        if n < app::SESSIONS { app::session_key(n) } else { side_chats::fork_key(self.cli.zendo_id(n)) }
    }
}

/// The number of the agent session of the thread `key`; `SESSIONS` for another thread.
pub fn session_of(key: &str) -> usize {
    use crate::core::app::{SESSIONS, session_key};
    (0..SESSIONS).find(|n| session_key(*n) == key).unwrap_or(SESSIONS)
}

#[cfg(test)]
#[path = "agent_tests.rs"]
mod tests;
