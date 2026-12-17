//! The agent group, the parent of the components that talk with the agent (COMP-1, COMP-8,
//! COMP-10): the link to the agent process, the chat threads, the terminals of Claude Code, the
//! chat inputs, the message board, the waiting view, and the names, titles and names of pasted
//! images that the name model writes. They send each other out-messages, so they have one parent
//! below the root.
mod cmd;
mod event;
mod reads;
mod view;
mod wrap;
pub use cmd::Cmd;
pub use event::Heard;

use crate::core::app::{BoardLink, ChatView, Hold, Terminals, Threads, ViewMsg, ViewOut};
use crate::core::shared::agent;
use crate::core::shared::agent::api::Api;
use crate::core::{app, board_link, hold, images, jobs, link, names, side_chats, terms_io, titles, transcript};
use crate::core::images::ImageNames;
use crate::core::link::AgentLink;
use crate::core::board_link::BOARD_REQUEST;
use crate::core::chat_input::{ChatPane, ComposerMsg, ComposerOut, EditMsg, EditOut, window};
use crate::core::chat_input::{Msg as ChatMsg, Out as ChatOut};
use crate::core::shared::{At, Ticket};
use crate::core::jobs::Jobs;
use crate::core::side_chats::{FORK_ASK, SideChats};
use crate::core::terms_io::choice;
use crate::core::titles::Titles;
use chrono::{DateTime, Local};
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
    Terms(choice::Msg),
    Names(names::Msg),
    Titles(titles::Msg),
    View(ViewMsg),
    TermIo(terms_io::Msg),
    Jobs(jobs::Msg),
    Sides(side_chats::Msg),
    /// The drafts of the chat inputs: their load, the look at their changes, their save.
    Chat(ChatMsg),
    /// A message of the chat input of agent session `session`: its changes, its edits, its chip
    /// window.
    Input { session: usize, msg: ComposerMsg },
    Edit { session: usize, msg: EditMsg },
    Window { session: usize, msg: window::Msg },
    /// An event of the agent process, which the group gives to the child that owns it (ACT-2).
    Event(agent::Event),
    /// The question of the thread `key` did not go to the agent: the write of a note that it
    /// reads failed, for the reason `why`, which names the note (COMMAND-7).
    QuestionNotSent { key: String, why: String },
}

/// What the agent group tells the root.
#[derive(Debug)]
pub enum Out {
    /// A line for the status bar.
    Flash(String),
    /// What the transcript tells, where the root has to act.
    Transcript(transcript::Out),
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
    /// (`choice::Msg::PutInto`); show the chat of agent session `n`, and then show slot `n` on the
    /// full screen when it runs (`choice::Msg::Full`); a line for the status bar, as it is.
    OpenTerminal(usize),
    ThenPut { i: usize, command: String, run: bool },
    ShowSession(usize),
    ThenFull(usize),
    TermFlash(String),
    /// What the terminals tell the root: the messages of Claude Code, the programs that ended or
    /// did not start, the turns that ended, and the answers to the quit and to the slot of a fork.
    TermIo(terms_io::Said),
    Jobs(jobs::Out),
    Sides(side_chats::Out),
    Input { session: usize, out: ComposerOut },
    Edit { session: usize, out: EditOut },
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
    /// A command of the link for the runtime, which the root wraps (COMP-6): it goes after the
    /// asks of the library.
    LinkAsk(Cmd),
    /// The light model of the key hints that the runtime found (REKEY-6).
    Hints(Option<Api>),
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

/// What the choice of a terminal tells the root: what to show, and a command, which goes on as a
/// command of the group.
fn terms_said(o: choice::Out) -> Out {
    match o {
        choice::Out::Open(i) => Out::OpenTerminal(i),
        choice::Out::Then { i, command, run } => Out::ThenPut { i, command, run },
        choice::Out::Session(n) => Out::ShowSession(n),
        choice::Out::ThenFull(n) => Out::ThenFull(n),
        choice::Out::Flash(text) => Out::TermFlash(text),
        choice::Out::Cmd(cmd) => Out::TermsAsk(Cmd::Term(cmd)),
    }
}

/// What the chat pane tells: a command goes on to the root as a command of the group.
fn chat_said(o: ChatOut) -> Out {
    match o {
        ChatOut::Input { session, out } => Out::Input { session, out },
        ChatOut::Edit { session, out } => Out::Edit { session, out },
        ChatOut::Flash(text) => Out::ChipFlash(text),
        ChatOut::Cancel { session, ticket } => Out::ChipCancel { session, ticket },
        ChatOut::Do(cmd) => Out::Ask(Cmd::ChatInput(cmd)),
        ChatOut::FilesListed { session, files } => Out::FilesListed { session, files },
        ChatOut::Dropped { text, files } => Out::Dropped { text, files },
        ChatOut::Due => Out::DraftsDue,
    }
}

/// What the terminals tell goes on to the root, and a command goes on as a command of the group.
fn term_io_said(o: terms_io::Out) -> Out {
    match o {
        terms_io::Out::Said(said) => Out::TermIo(said),
        terms_io::Out::Cmd(cmd) => Out::TermsAsk(Cmd::Term(cmd)),
    }
}

impl Agent {
    /// The agent group of a run in the repository `root`, with its terminals and a link that
    /// names sessions with `name_model`; with `naming_off` nothing names (PROFILE-14).
    pub fn of(name_model: Option<String>, naming_off: bool, cli: Terminals, root: PathBuf) -> Agent {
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
                transcript::update(&mut self.threads, msg, at).into_iter().for_each(|o| self.transcript_said(o, at, out));
            }
            Msg::Hold(msg) => {
                let outs = hold::update(&mut self.hold, msg);
                self.hold_said(outs, at, out);
            }
            Msg::Board(msg) => out.extend(self.board.update(msg).into_iter().map(Out::Board)),
            // The root opens a terminal before its command goes in: the order stays with the root.
            Msg::Terms(msg) => out.extend(self.cli.choose(msg).into_iter().map(terms_said)),
            Msg::Names(msg) => out.extend(self.names.update(msg).into_iter().map(Out::Names)),
            Msg::Titles(msg) => out.extend(self.titles.update(msg).into_iter().map(Out::Titles)),
            Msg::View(msg) => {
                let (said, told) = view::view_msg(&mut self.view, &mut self.threads, msg, at);
                told.into_iter().for_each(|o| self.transcript_said(o, at, out));
                out.extend(said.into_iter().map(Out::View));
            }
            Msg::Edit { session, msg } => self.chat_msg(ChatMsg::Edit { session, msg }, at, out),
            Msg::Window { session, msg } => self.chat_msg(ChatMsg::Window { session, msg }, at, out),
            Msg::Input { session, msg } => self.chat_msg(ChatMsg::Input { session, msg }, at, out),
            Msg::Chat(msg) => self.chat_msg(msg, at, out),
            Msg::Jobs(msg) => self.jobs.update(msg, at.instant).into_iter().for_each(|o| self.job_said(o, at, out)),
            Msg::Sides(msg) => self.sides_msg(msg, at, out),
            // The root takes the messages of Claude Code and the ends in their order: a new Claude
            // session needs the sessions that the repository keeps (NAMES-4, SESSIONS-13).
            Msg::TermIo(msg) => out.extend(terms_io::update(&mut self.cli, msg, at.instant).into_iter().map(term_io_said)),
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
        out.extend(self.chat.update(msg, at).into_iter().map(chat_said));
    }

    /// A message of the side chats. A tab that closes takes its chat input with it (ASIDE-12),
    /// the answer to an edit of a fork inside its worktree goes to the agent (FORK-10, ASK-1), and
    /// a question for the runtime goes up as a command of the group (COMP-6); the root hears the
    /// other outs.
    fn sides_msg(&mut self, msg: side_chats::Msg, at: At, out: &mut Vec<Out>) {
        use crate::core::side_chats::Out as SidesOut;
        let outs = self.sides.update(msg);
        for o in &outs {
            if let SidesOut::Closed { input, .. } = o {
                self.chat.update(ChatMsg::Forget(*input), at);
            }
        }
        for o in outs {
            match o {
                SidesOut::Allow { request, option } => self.route(Msg::Link(link::Msg::Send(agent::Cmd::Answer { request, option })), at, out),
                SidesOut::Ask(ask) => out.push(Out::Ask(Cmd::Forks(ask))),
                o => out.push(Out::Sides(o)),
            }
        }
    }

    /// The throwaway session of a job that ended goes at the agent; the root routes its answer.
    fn job_said(&mut self, o: jobs::Out, at: At, out: &mut Vec<Out>) {
        if let jobs::Out::Ended { key, .. } = &o {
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

    fn transcript_said(&mut self, o: transcript::Out, at: At, out: &mut Vec<Out>) {
        use crate::core::transcript::Out as T;
        match o {
            T::Prompt { key, known, text, attach, reads } => {
                self.route(Msg::Link(link::Msg::Send(agent::Cmd::Prompt { key, known, text, attach, reads })), at, out);
            }
            // The answer of the user to an edit of a fork outside its worktree goes to the
            // permission of the agent (FORK-10).
            T::Reply { request, picks } if (FORK_ASK..BOARD_REQUEST).contains(&request) => {
                let option = picks.as_deref().and_then(|p| p.first()).and_then(|p| p.values.first()).cloned();
                self.route(Msg::Link(link::Msg::Send(agent::Cmd::Answer { request: request - FORK_ASK, option })), at, out);
            }
            T::Reply { request, picks } => {
                let to = picks.as_deref().and_then(|p| p.first()).and_then(|p| p.values.first()).and_then(|v| v.parse().ok());
                // The choice of the user goes to the journal with the command of the board.
                let board = self.board.update(board_link::Msg::Reply { request, to });
                let replied = board.iter().any(|o| matches!(o, board_link::Out::Replied));
                out.extend(board.into_iter().map(Out::Board));
                if !replied {
                    self.route(Msg::Link(link::Msg::Send(agent::Cmd::Reply { request, picks })), at, out);
                }
            }
            // The questions of the queue go back into the input of the session of the thread,
            // also while another one is active (CLAUDE-47).
            T::Queued { key, parts } if session_of(&key) < app::SESSIONS => {
                let session = session_of(&key);
                self.chat.update(ChatMsg::Input { session, msg: ComposerMsg::PutBack(parts.join("\n")) }, at);
            }
            T::Held(key) => {
                out.push(Out::Reload);
                // The slot of a fork is the one that its terminal has (FORK-20).
                let n = side_chats::fork_id(&key).and_then(|zid| self.cli.slot_of_fork(zid)).unwrap_or_else(|| session_of(&key));
                self.route(Msg::Hold(hold::Msg::TurnEnded(n)), at, out);
            }
            other => out.push(Out::Transcript(other)),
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
