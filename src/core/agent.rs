//! The agent group, the parent of the components that talk with the agent (COMP-1, COMP-8,
//! COMP-10): the link to the agent process, the chat threads, the terminals of Claude Code, the
//! chat inputs, the message board, the waiting view, and the names and titles that the name model
//! writes. They send each other out-messages, so they have one parent below the root.
mod cmd;
mod reads;
mod view;
pub use cmd::Cmd;

use crate::core::app::{AgentLink, BoardLink, ChatMsg, ChatPane, ChatView, Hold, Terminals, Threads};

/// The models of the agent group.
#[derive(Default)]
pub struct Agent {
    /// The connection to the agent, and the questions for the names of sessions and images.
    link: AgentLink,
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
    names: crate::core::names::Names,
    /// The closed floats and the questions for their titles (FLOAT-19).
    titles: crate::core::titles::Titles,
    /// The job of the agent in the background, and the recaps, reviews and metadata that wait.
    jobs: crate::core::jobs::Jobs,
    /// The side chats and the forks of the agent sessions, the second row of tabs (ASIDE, FORK).
    sides: crate::core::side_chats::SideChats,
}

/// A message of the agent group: the message of one child (COMP-5).
#[derive(Debug)]
pub enum Msg {
    Link(crate::core::app::LinkMsg),
    Transcript(crate::core::transcript::Msg),
    Hold(crate::core::hold::Msg),
    Board(crate::core::board_link::Msg),
    Terms(crate::core::terms_io::choice::Msg),
    Names(crate::core::names::Msg),
    Titles(crate::core::titles::Msg),
    View(crate::core::app::ViewMsg),
    TermIo(crate::core::terms_io::Msg),
    /// The slash commands of the agent, for the chat inputs.
    Commands(Vec<crate::agent::Command>),
    Jobs(crate::core::jobs::Msg),
    Sides(crate::core::side_chats::Msg),
    /// The drafts of the chat inputs: their load, the look at their changes, their save.
    Chat(crate::core::app::ChatMsg),
    /// A message of the chat input of agent session `session`: its changes, its edits, its chip
    /// window.
    Input { session: usize, msg: crate::core::app::ComposerMsg },
    Edit { session: usize, msg: crate::core::chat_input::Msg },
    Window { session: usize, msg: crate::core::chat_input::window::Msg },
}

/// What the agent group tells the root.
#[derive(Debug)]
pub enum Out {
    /// A line for the status bar.
    Flash(String),
    /// What the transcript tells, where the root has to act.
    Transcript(crate::core::transcript::Out),
    /// A held turn ended: the agent may have changed files.
    Reload,
    /// Start Claude Code for agent session `n`, with the prompt to continue after a stop
    /// (HANDOFF-5, HANDOFF-11).
    StartCli { n: usize, stopped: bool },
    /// What the board, the terminals, the names and the titles tell the root.
    Board(crate::core::board_link::Out),
    Terms(crate::core::terms_io::choice::Out),
    Names(crate::core::names::Out),
    Titles(crate::core::titles::Out),
    View(crate::core::app::ViewOut),
    TermIo(crate::core::terms_io::Out),
    Jobs(crate::core::jobs::Out),
    Sides(crate::core::side_chats::Out),
    Input { session: usize, out: crate::core::app::ComposerOut },
    Edit { session: usize, out: crate::core::chat_input::Out },
    Window { session: usize, out: crate::core::chat_input::window::Out },
    /// The drafts of the chat inputs are due for their save.
    DraftsDue,
    /// A command of the link for the runtime: it goes after the asks of the library.
    LinkAsk(crate::core::app::Cmd),
    /// A command of the terminals for the runtime: it goes after those of the link.
    TermsAsk(crate::core::app::Cmd),
    /// A command of a child of the group for the runtime, which the root wraps (COMP-6).
    Ask(Cmd),
}

/// What the choice of a terminal tells: a command goes on to the root.
fn terms_said(o: crate::core::terms_io::choice::Out) -> Out {
    match o {
        crate::core::terms_io::choice::Out::Cmd(cmd) => Out::TermsAsk(crate::core::app::Cmd::Term(cmd)),
        o => Out::Terms(o),
    }
}

/// What the terminals tell: a command goes on to the root.
fn term_io_said(o: crate::core::terms_io::Out) -> Out {
    match o {
        crate::core::terms_io::Out::Cmd(cmd) => Out::TermsAsk(crate::core::app::Cmd::Term(cmd)),
        o => Out::TermIo(o),
    }
}

impl Agent {
    /// The agent group of a run, with its link and its terminals.
    pub fn of(link: AgentLink, cli: Terminals) -> Agent {
        Agent { link, cli, ..Agent::default() }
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
    /// group (COMP-7, COMP-8), the others go to the root. `now`: the time of the message.
    pub fn update(&mut self, msg: Msg, now: std::time::Instant) -> Vec<Out> {
        let mut out = Vec::new();
        self.route(msg, now, &mut out);
        out
    }

    fn route(&mut self, msg: Msg, now: std::time::Instant, out: &mut Vec<Out>) {
        match msg {
            Msg::Link(msg) => self.link.update(msg).into_iter().for_each(|o| self.link_said(o, now, out)),
            Msg::Transcript(msg) => {
                view::before_event(&mut self.view, &self.threads, &msg);
                crate::core::transcript::update(&mut self.threads, msg).into_iter().for_each(|o| self.transcript_said(o, now, out));
            }
            Msg::Hold(msg) => {
                let outs = crate::core::hold::update(&mut self.hold, msg);
                self.hold_said(outs, now, out);
            }
            Msg::Board(msg) => out.extend(self.board.update(msg).into_iter().map(Out::Board)),
            // The root opens a terminal before its command goes in: the order stays with the root.
            Msg::Terms(msg) => out.extend(self.cli.choose(msg).into_iter().map(terms_said)),
            Msg::Names(msg) => out.extend(self.names.update(msg).into_iter().map(Out::Names)),
            Msg::Titles(msg) => out.extend(self.titles.update(msg).into_iter().map(Out::Titles)),
            Msg::View(msg) => {
                let (said, told) = view::view_msg(&mut self.view, &mut self.threads, msg);
                told.into_iter().for_each(|o| self.transcript_said(o, now, out));
                out.extend(said.into_iter().map(Out::View));
            }
            Msg::Commands(list) => self.chat_msg(0, ChatMsg::Commands(list), out),
            Msg::Edit { session, msg } => self.chat_msg(session, ChatMsg::Edit { session, msg }, out),
            Msg::Window { session, msg } => self.chat_msg(session, ChatMsg::Window { session, msg }, out),
            Msg::Input { session, msg } => self.chat_msg(session, ChatMsg::Input { session, msg }, out),
            Msg::Chat(msg) => self.chat_msg(0, msg, out),
            Msg::Jobs(msg) => self.jobs.update(msg).into_iter().for_each(|o| self.job_said(o, now, out)),
            Msg::Sides(msg) => self.sides_msg(msg, now, out),
            // The root takes the messages of Claude Code and the ends in their order: a new Claude
            // session needs the sessions that the repository keeps (NAMES-4, SESSIONS-13).
            Msg::TermIo(msg) => out.extend(crate::core::terms_io::update(&mut self.cli, msg).into_iter().map(term_io_said)),
        }
    }

    /// A message of the chat pane; what the input of `session` tells goes to the root.
    fn chat_msg(&mut self, session: usize, msg: ChatMsg, out: &mut Vec<Out>) {
        use crate::core::app::ChatOut;
        out.extend(self.chat.update(msg).into_iter().map(|o| match o {
            ChatOut::Input(o) => Out::Input { session, out: o },
            ChatOut::Edit(o) => Out::Edit { session, out: o },
            ChatOut::Window(o) => Out::Window { session, out: o },
            ChatOut::Due => Out::DraftsDue,
        }));
    }

    /// A message of the side chats. A tab that closes takes its chat input with it (ASIDE-12),
    /// the answer to an edit of a fork inside its worktree goes to the agent (FORK-10, ASK-1), and
    /// a question for the runtime goes up as a command of the group (COMP-6); the root hears the
    /// other outs.
    fn sides_msg(&mut self, msg: crate::core::side_chats::Msg, now: std::time::Instant, out: &mut Vec<Out>) {
        use crate::core::side_chats::Out as SidesOut;
        let outs = self.sides.update(msg);
        for o in &outs {
            if let SidesOut::Closed { input, .. } = o {
                self.chat.update(ChatMsg::Forget(*input));
            }
        }
        for o in outs {
            match o {
                SidesOut::Allow { request, option } => self.route(Msg::Link(crate::core::app::LinkMsg::Send(crate::agent::Cmd::Answer { request, option })), now, out),
                SidesOut::Ask(ask) => out.push(Out::Ask(Cmd::Forks(ask))),
                o => out.push(Out::Sides(o)),
            }
        }
    }

    /// The throwaway session of a job that ended goes at the agent; the root routes its answer.
    fn job_said(&mut self, o: crate::core::jobs::Out, now: std::time::Instant, out: &mut Vec<Out>) {
        if let crate::core::jobs::Out::Ended { key, .. } = &o {
            self.route(Msg::Link(crate::core::app::LinkMsg::Send(crate::agent::Cmd::Forget { key: key.clone() })), now, out);
        }
        out.push(Out::Jobs(o));
    }

    fn link_said(&mut self, o: crate::core::app::LinkOut, now: std::time::Instant, out: &mut Vec<Out>) {
        use crate::agent::{Attachment, Cmd};
        use crate::core::app::{LinkMsg, LinkOut};
        use crate::core::images::{IMAGE_PROMPT, Out as Images};
        let send = |cmd| Msg::Link(LinkMsg::Send(cmd));
        match o {
            LinkOut::Flash(text) => out.push(Out::Flash(text)),
            LinkOut::Cmd(cmd) => out.push(Out::LinkAsk(cmd)),
            LinkOut::Images(Images::AskApi(path)) => {
                let question = crate::agent::api::Question::Image(path.clone());
                self.route(Msg::Link(LinkMsg::AskApi { question, prompt: IMAGE_PROMPT.into(), image: Some(path) }), now, out);
            }
            LinkOut::Images(Images::Ask { key, path }) => {
                if let Some(model) = self.link.name_model() {
                    self.route(send(Cmd::Model { key: key.clone(), model }), now, out);
                }
                let attach = vec![Attachment::Image(path)];
                self.route(send(Cmd::Prompt { key, known: None, text: IMAGE_PROMPT.into(), attach, reads: Vec::new() }), now, out);
            }
            LinkOut::Images(Images::Forget(key)) => self.route(send(Cmd::Forget { key }), now, out),
            LinkOut::Images(Images::Named { path, name }) => self.chat_msg(0, ChatMsg::LabelImage { path, name }, out),
        }
    }

    fn transcript_said(&mut self, o: crate::core::transcript::Out, now: std::time::Instant, out: &mut Vec<Out>) {
        use crate::core::transcript::Out as T;
        match o {
            T::Prompt { key, known, text, attach, reads } => {
                self.route(Msg::Link(crate::core::app::LinkMsg::Send(crate::agent::Cmd::Prompt { key, known, text, attach, reads })), now, out);
            }
            // The answer of the user to an edit of a fork outside its worktree goes to the
            // permission of the agent (FORK-10).
            T::Reply { request, picks } if (crate::core::side_chats::FORK_ASK..crate::core::board_link::BOARD_REQUEST).contains(&request) => {
                let option = picks.as_deref().and_then(|p| p.first()).and_then(|p| p.values.first()).cloned();
                self.route(Msg::Link(crate::core::app::LinkMsg::Send(crate::agent::Cmd::Answer { request: request - crate::core::side_chats::FORK_ASK, option })), now, out);
            }
            T::Reply { request, picks } => {
                let to = picks.as_deref().and_then(|p| p.first()).and_then(|p| p.values.first()).and_then(|v| v.parse().ok());
                // The choice of the user goes to the journal with the command of the board.
                let board = self.board.update(crate::core::board_link::Msg::Reply { request, to });
                let replied = board.iter().any(|o| matches!(o, crate::core::board_link::Out::Replied));
                out.extend(board.into_iter().map(Out::Board));
                if !replied {
                    self.route(Msg::Link(crate::core::app::LinkMsg::Send(crate::agent::Cmd::Reply { request, picks })), now, out);
                }
            }
            // The questions of the queue go back into the input of the session of the thread,
            // also while another one is active (CLAUDE-47).
            T::Queued { key, parts } if session_of(&key) < crate::core::app::SESSIONS => {
                let session = session_of(&key);
                self.chat.update(ChatMsg::Input { session, msg: crate::core::app::ComposerMsg::PutBack(parts.join("\n")) });
            }
            T::Held(key) => {
                out.push(Out::Reload);
                // The slot of a fork is the one that its terminal has (FORK-20).
                let n = crate::core::side_chats::fork_id(&key).and_then(|zid| self.cli.slot_of_fork(zid)).unwrap_or_else(|| session_of(&key));
                self.route(Msg::Hold(crate::core::hold::Msg::TurnEnded(n)), now, out);
            }
            other => out.push(Out::Transcript(other)),
        }
    }

    fn hold_said(&mut self, outs: Vec<crate::core::hold::Out>, now: std::time::Instant, out: &mut Vec<Out>) {
        use crate::core::hold::Out as H;
        use crate::core::transcript::Msg as T;
        let mut late = false;
        for o in outs {
            match o {
                H::Cancel(n) => self.route(Msg::Link(crate::core::app::LinkMsg::Send(crate::agent::Cmd::Cancel { key: self.key_of_slot(n) })), now, out),
                H::Late(n) => {
                    self.route(Msg::Transcript(T::Late { key: self.key_of_slot(n), now }), now, out);
                    late = true;
                }
                // The queued questions go to the chat input first (HANDOFF-11).
                H::Start { n, stopped } => {
                    self.route(Msg::Transcript(T::TakeQueue(self.key_of_slot(n))), now, out);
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
        if n < crate::core::app::SESSIONS { crate::core::app::session_key(n) } else { crate::core::side_chats::fork_key(self.cli.zendo_id(n)) }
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
