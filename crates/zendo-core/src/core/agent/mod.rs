//! The Agent pillar (docs/zendo/internals/pillars.md) and its group, the parent of the components
//! that talk with the agent (COMP-1, COMP-8, COMP-10): the link to the agent process, the chat
//! threads, the terminals of Claude Code, the chat inputs, the message board, the waiting view,
//! and the names, titles and names of pasted images that the name model writes, the background
//! processes and the log of the agent. They send each other out-messages, so they have one parent
//! below the root.
mod answers;
pub(in crate::core::agent) mod ask_msgs;
mod asks;
pub(in crate::core::agent) mod background_work;
mod board;
mod chat_answers;
mod cmd;
pub(in crate::core::agent) mod connection;
pub(in crate::core::agent) mod conversation;
mod event;
mod input;
pub(in crate::core::agent) mod input_msgs;
mod lift;
mod out;
mod place;
mod processes;
mod reads;
mod said;
pub(in crate::core::agent) mod sessions;
mod settle;
mod settle_rows;
pub(in crate::core::agent) mod side_msgs;
mod slots;
mod start;
mod steps_at;
mod tab_reads;
pub(in crate::core::agent) mod term_msgs;
mod terms;
pub(in crate::core::agent) mod thread_msgs;
mod view_draw;
pub(in crate::core::agent) mod view_msgs;
mod view_reads;
mod wish;
mod wish_input;
mod wrap;
pub use board::Sub;
pub use cmd::Cmd;
pub use event::Heard;
// The answers of the runtime, one type for each kind of effect (ADR 0043).
pub use answers::{LightModel, LogLines, NotSent, RecapRead, Scan, Stop};
pub use chat_answers::{ChipOpened, FilesDropped, FilesListed};
pub use out::{Out, Told};
pub use settle::Settle;
pub use start::Start;
pub use wish::Wish;
pub use wish_input::{AnswerKey, InputWish, SpecTask};
// The messages of the chat input that carry a type of `text`, which the root still builds: the
// key of the date selector and the typed char (`input_msgs.rs`, COMP-5, step S6).
pub use conversation::{ComposerMsg, EditMsg};
// The threads, which the root reads (step S6).
pub use conversation::{Thread, Threads};

/// The rows of a thread for the view of the root: the rows after its items, the time of a step,
/// the chips of a message and the rows of a question (VIEW-1, MODEL-7).
pub mod lay {
    pub(in crate::core) use super::conversation::lay::{chip_inks, quiet_at, room_ends_at, spin};
}

use crate::core::shared::At;
use crate::core::shared::agent;
use crate::core::shared::shown::AgentShown;
use background_work::BackgroundWork;
use connection::Connection;
use conversation::Conversation;
use sessions::Sessions;
use std::path::PathBuf;

/// The models of the agent group.
#[derive(Default)]
pub struct Agent {
    /// The connection: the link to the agent and its light model, and the log of the agent.
    connection: Connection,
    /// The conversation: the chat threads, the view of the chat pane, the chat inputs, the session
    /// view that waits and the names of pasted images.
    conversation: Conversation,
    /// The sessions: the terminals of Claude Code and of the shells, the message board, the
    /// questions for the names of the agent sessions, and the side chats and the forks.
    sessions: Sessions,
    /// The background work: the job of the agent in a throwaway session with the recaps, reviews
    /// and metadata that wait for it, the titles of the floats, and the background processes.
    work: BackgroundWork,
    /// The root of the repository: the files that the agent names are from it (ACT-6), and the
    /// worktrees of the forks are in it (FORK-10).
    root: PathBuf,
    /// Nothing names a session, a note or an image in this run: a setting of the run (PROFILE-14).
    naming_off: bool,
    /// What the children told by their outs, which the group decides its routes with (COMP-3,
    /// COMP-7): a light model of the names answers and zendo checks its login (NAMES-15,
    /// NAMES-21), the agent copies no session (ASIDE-6), and the agent can take a job (WORK-9).
    api_ready: bool,
    api_pending: bool,
    cannot_fork: bool,
    takes_job: bool,
}

/// A message of the agent group: the message of one child (COMP-5).
#[derive(Debug)]
pub enum Msg {
    /// A message of the connection: the link to the agent and the log of the agent.
    Connection(connection::Msg),
    /// A message of the conversation: the threads, the view, the chat inputs, the session view that
    /// waits and the names of images.
    Conversation(conversation::Msg),
    /// A message of the sessions: the terminals, the board, the names, the side chats and the
    /// forks.
    Sessions(sessions::Msg),
    /// A message of the background work: the jobs, the titles and the background processes.
    Work(background_work::Msg),
    /// An event of the agent process, which the group gives to the child that owns it (ACT-2).
    Event(agent::Event),
    /// What the runtime tells of the light model, of the background processes and of the lines of
    /// the log, each typed by its effect; the group gives it to the child whose command it answers
    /// (COMP-6, ADR 0043).
    LightModel(LightModel),
    Scan(Scan),
    Stop(Stop),
    LogLines(LogLines),
    RecapRead(RecapRead),
    /// What the runtime read for the chat inputs, each typed by its effect (ADR 0043).
    FilesListed(FilesListed),
    ChipOpened(ChipOpened),
    FilesDropped(FilesDropped),
    /// After a message: the group asks for a due name or title, starts the next job of the agent
    /// and ticks its board, with what the root knows (`Settle`) (COMP-3, COMP-7).
    Settle(Settle),
    /// Ask for the name of agent session `n`, whose Claude session is `id`, with the names that
    /// the other sessions took, `taken` (NAMES-2, NAMES-17).
    NameQuestion {
        n: usize,
        id: String,
        taken: Vec<String>,
    },
    /// The question of the thread `key` did not go to the agent: the write of a note that it
    /// reads failed, for the reason that it names (COMMAND-7).
    QuestionNotSent(NotSent),
    /// Lay the rows after the items of the thread `key`, `w` wide, from the facts of the root:
    /// those of the chat pane (`pane`), else those of the session view that waits (MODEL-7).
    LayAfter {
        key: String,
        w: usize,
        facts: Box<agent::AfterFacts>,
        pane: bool,
    },
    /// An act that the root asks, which the group decides with its facts (ADR 0048, rule 2).
    Wish(Wish),
}

impl Agent {
    /// The agent group of a run: its terminals and its link are built from `start` (COMP-1).
    pub fn of(start: Start) -> Agent {
        let Start {
            name_model,
            naming_off,
            root,
            at,
            env,
            shell_env,
            programs,
        } = start;
        Agent {
            connection: Connection::of(name_model, naming_off),
            sessions: Sessions::of_run(at, (env, shell_env), programs),
            root,
            naming_off,
            ..Agent::default()
        }
    }

    /// The message goes to its child; the out-messages that one child gives another stay in the
    /// group (COMP-7, COMP-8), the others go to the root. `at`: the time of the message (MSG-3).
    pub fn update(&mut self, msg: Msg, at: At) -> Vec<Out> {
        let before = self.shown();
        let mut out = Vec::new();
        self.route(msg, at, &mut out);
        let shown = self.shown();
        if shown != before {
            out.push(Out::Shown(shown));
        }
        out
    }

    /// The facts of the group that choose the receiver of a key, a click or a paste (D-R1-2).
    fn shown(&self) -> AgentShown {
        AgentShown {
            chat: self.chat_shown(),
            full_screen: self.full_screen(),
            pane_slot: self.pane_slot(),
            held: self.hold().is_some(),
        }
    }

    fn route(&mut self, msg: Msg, at: At, out: &mut Vec<Out>) {
        match msg {
            Msg::Connection(msg) => self
                .connection
                .update(msg, at.instant)
                .into_iter()
                .for_each(|o| said::connection_said(self, o, at, out)),
            Msg::Conversation(msg) => self
                .conversation
                .update(msg, at)
                .into_iter()
                .for_each(|o| said::conversation_said(self, o, at, out)),
            Msg::Settle(s) => settle::settle(self, s, at, out),
            Msg::Work(msg) => self.work_msg(msg, at, out),
            Msg::Sessions(msg) => self.sessions_msg(msg, at, out),
            Msg::Event(e) => event::event(self, e, at, out),
            Msg::LightModel(answer) => self.route(answer.into_msg(), at, out),
            Msg::Scan(answer) => self.route(answer.into_msg(), at, out),
            Msg::Stop(answer) => self.route(answer.into_msg(), at, out),
            Msg::LogLines(answer) => self.route(answer.into_msg(), at, out),
            Msg::RecapRead(answer) => self.route(answer.into_msg(), at, out),
            Msg::FilesListed(answer) => self.route(answer.into_msg(), at, out),
            Msg::ChipOpened(answer) => self.route(answer.into_msg(), at, out),
            Msg::FilesDropped(answer) => self.route(answer.into_msg(), at, out),
            Msg::NameQuestion { n, id, taken } => {
                let ask = conversation::Msg::name_question(n, id, taken);
                self.route(Msg::Conversation(ask), at, out)
            }
            // The root says so in the thread and ends its turn between the reads of the thread: it
            // writes the error with the name of the profile, and the end of a turn moves the forks
            // and the editor (COMMAND-7).
            Msg::QuestionNotSent(not_sent) => {
                let (key, why) = not_sent.into_parts();
                out.push(Out::Heard(Heard::NotSent { key, why }))
            }
            Msg::LayAfter {
                key,
                w,
                facts,
                pane,
            } => self.lay_after((key, w, pane), facts, at, out),
            Msg::Wish(wish) => self.wish(wish, at, out),
        }
    }
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "support_tests.rs"]
mod support;
