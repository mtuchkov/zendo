//! The Agent pillar (docs/zendo/internals/pillars.md) and its group, the parent of the components
//! that talk with the agent (COMP-1, COMP-8, COMP-10): the link to the agent process, the chat
//! threads, the terminals of Claude Code, the chat inputs, the message board, the waiting view,
//! and the names, titles and names of pasted images that the name model writes. They send each
//! other out-messages, so they have one parent below the root. The background processes and the
//! log of the agent live in the pillar too, but their parent is the leaving group of the root.
pub(in crate::core::agent) mod agent_log;
mod ask_msgs;
mod asks;
pub(in crate::core::agent) mod background;
mod board;
pub(in crate::core::agent) mod board_link;
pub(in crate::core::agent) mod chat_input;
mod cmd;
mod event;
pub(in crate::core::agent) mod hold;
pub(in crate::core::agent) mod images;
mod input;
pub(in crate::core::agent) mod jobs;
mod lift;
pub(in crate::core::agent) mod link;
pub(in crate::core::agent) mod meta;
pub(in crate::core::agent) mod names;
mod out;
mod reads;
pub(in crate::core::agent) mod recaps;
pub(in crate::core::agent) mod reviews;
mod said;
mod settle;
mod settle_rows;
pub(in crate::core::agent) mod side_chats;
mod start;
mod steps_at;
mod terms;
pub(in crate::core::agent) mod terms_io;
pub(in crate::core::agent) mod titles;
pub(in crate::core::agent) mod transcript;
mod view;
mod view_msgs;
mod view_reads;
mod wrap;
pub use board::Sub;
pub use cmd::Cmd;
pub use event::Heard;
// The prompt with which Claude Code goes on after a stop (`Out::StartCli`, HANDOFF-5).
pub use hold::CONTINUE;
// The time after a stop in which a second `ctrl-o` does not hold again (HANDOFF-1).
pub use hold::HOLD_AGAIN;
pub use out::{InputOut, Out};
pub use settle::Settle;
pub use start::Start;
// The commands of the children, the news that answers them, and the types that they carry
// (COMP-6, PILLAR-4).
pub use board_link::{BoardAsk, BoardWatch, Cmd as BoardCmd};
pub use chat_input::{Cmd as ChatCmd, News as ChatNews};
pub use jobs::{Cmd as JobsCmd, Out as JobsOut, RecapJob};
pub use link::{Cmd as LinkCmd, Find, News as LinkNews, Question as LinkQuestion};
pub use recaps::{Cmd as RecapsCmd, News as RecapsNews};
pub use side_chats::{Cmd as ForkCmd, Told};
pub use terms_io::{News as TermNews, TermCmd};
// What the names, the titles and the reviews tell the root (`Out::Names`, `Out::Titles`).
pub use names::Out as NamesOut;
pub use reviews::{Review, Reviews};
pub use titles::Out as TitlesOut;
// The messages of the children, which the root still builds: the constructors of `Msg` replace
// them one by one (COMP-5, step S6).
pub use board_link::Msg as BoardMsg;
pub use chat_input::{ComposerMsg, EditMsg};
pub use side_chats::Msg as SidesMsg;
pub use terms_io::Msg as TermMsg;
pub use transcript::Msg as TranscriptMsg;
pub use transcript::{Choice, FrozenMsg};
// The background processes and the log of the agent, which the leaving group of the root holds
// until they move into the group (decision D-S6-1).
pub use agent_log::{AgentLog, Cmd as LogCmd, Msg as LogMsg, Out as LogOut};
pub use background::{Background, Bg, Cmd as BgCmd, Msg as BgMsg, Out as BgOut};
// The time between the steps of the name of an agent session (NAMES).
pub use names::STEP_TIME as NAME_STEP_TIME;
// The tabs of the second row: the most of each kind, and the time of the confirm of a close
// (ASIDE-8, FORK-18).
pub use side_chats::{CONFIRM as TAB_CONFIRM, MOST as MOST_TABS};
// The chat inputs: the label of a chip as it shows, and the `@` suggestions (CLAUDE-16, CLAUDE-49).
pub use chat_input::composer::shown_chip;
pub use chat_input::{AT_ROWS, AtKey};
// The model of the threads and of their rows, which the chat view of the root reads and lays
// until it moves into the group (step S6, item 5).
pub use transcript::laid::{Laid, RowPlace, around, settles};
pub(in crate::core) use transcript::lay::item_inked;
pub use transcript::lay::{ItemInks, chat_doc};
pub use transcript::{Frozen, Thread, Threads};

// What the unit tests of the root build and read of the model of the threads and of the
// background, until they move into the group (step S6, items 5 and 8).
#[cfg(test)]
pub(in crate::core) use side_chats::FORK_ASK;
#[cfg(test)]
pub(in crate::core) use transcript::laid::{COUNT_BYTES, Work};
#[cfg(test)]
pub(in crate::core) use transcript::lay::{
    Blocks, MessageChips, PLAY, agent_inked, question_of, user_inked,
};
#[cfg(test)]
pub(in crate::core) use transcript::update as transcript_update;

/// The rows of a thread for the view of the root: the rows after its items, the time of a step,
/// the chips of a message and the rows of a question (VIEW-1, MODEL-7).
pub mod lay {
    pub use super::transcript::lay::after::fill;
    pub(in crate::core) use super::transcript::lay::after::{
        down, queue, quiet_at, room_ends_at, said, session, spin, starting, status,
    };
    pub(in crate::core) use super::transcript::lay::chips::chip_inks;
    #[cfg(test)]
    pub(in crate::core) use super::transcript::lay::questions::rows as question_rows;
    pub(in crate::core) use super::transcript::lay::steps::shown_time;
    #[cfg(test)]
    pub(in crate::core) use super::transcript::lay::steps::tool_rows;
}

use crate::core::app::{ChatView, ViewMsg};
use crate::core::shared::At;
use crate::core::shared::agent;
use board_link::BoardLink;
use chat_input::ChatPane;
use chat_input::Msg as ChatMsg;
use hold::Hold;
use images::ImageNames;
use jobs::Jobs;
use link::AgentLink;
use side_chats::SideChats;
use std::path::PathBuf;
use terms_io::Terminals;
use titles::Titles;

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
    /// reads failed, for the reason `why`, which names the note (COMMAND-7).
    QuestionNotSent {
        key: String,
        why: String,
    },
    /// Lay the items of the window of the thread `key`, `w` wide, in a view of `h` rows, and of a
    /// screen around it, until no row moves (MODEL-7, LAYOUT-3).
    SettleWindow {
        key: String,
        w: usize,
        h: usize,
    },
    /// Lay the items of the last `h` rows of the thread `key`, until no row moves (HANDOFF-1).
    SettleTail {
        key: String,
        h: usize,
    },
    /// The step under the cursor of the transcript in the thread `key` opens or closes (INTER-2).
    ToggleStep(String),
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
        let cli = Terminals::of_run(at, env, shell_env).with_programs(programs);
        Agent {
            link: AgentLink::with_name_model(name_model, naming_off),
            cli,
            root,
            ..Agent::default()
        }
    }

    /// The threads, for a unit test that builds a thread with chosen items; not in the program.
    #[cfg(test)]
    pub(in crate::core) fn threads_mut(&mut self) -> &mut Threads {
        &mut self.threads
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
            Msg::Link(msg) => self
                .link
                .update(msg, at.instant)
                .into_iter()
                .for_each(|o| said::link_said(self, o, at, out)),
            Msg::Images(msg) => self
                .images
                .update(msg)
                .into_iter()
                .for_each(|o| self.image_said(o, at, out)),
            Msg::Transcript(msg) => {
                view::before_event(&mut self.view, &self.threads, &msg);
                transcript::update(&mut self.threads, msg, at)
                    .into_iter()
                    .for_each(|o| lift::transcript_said(self, o, at, out));
            }
            Msg::Hold(msg) => {
                let outs = hold::update(&mut self.hold, msg);
                said::hold_said(self, outs, at, out);
            }
            Msg::Settle(s) => settle::settle(self, s, at, out),
            Msg::Board(msg) => out.extend(
                self.board
                    .update(msg)
                    .into_iter()
                    .filter_map(lift::board_said),
            ),
            Msg::Names(msg) if asks::name_waits(&self.link, &msg) => {}
            Msg::Names(msg) => out.extend(self.names.update(msg).into_iter().map(Out::Names)),
            Msg::Titles(msg) if asks::title_waits(&self.link, &msg) => {}
            Msg::Titles(msg) => out.extend(self.titles.update(msg).into_iter().map(Out::Titles)),
            Msg::View(msg) => {
                let (said, told) = view::view_msg(&mut self.view, &mut self.threads, msg, at);
                told.into_iter()
                    .for_each(|o| lift::transcript_said(self, o, at, out));
                out.extend(said.into_iter().filter_map(out::view_said));
            }
            Msg::Chat(msg) => self.chat_msg(msg, at, out),
            Msg::Jobs(msg) => self
                .jobs
                .update(msg, at)
                .into_iter()
                .for_each(|o| said::job_said(self, o, at, out)),
            Msg::Sides(msg) => lift::sides_msg(self, msg, at, out),
            // The root takes the messages of Claude Code and the ends in their order: a new Claude
            // session needs the sessions that the repository keeps (NAMES-4, SESSIONS-13).
            // The root opens a terminal before its command goes in: the order stays with the root.
            Msg::Terms(msg) => out.extend(
                terms_io::update(&mut self.cli, msg, at.instant)
                    .into_iter()
                    .map(out::term_io_said),
            ),
            Msg::Event(e) => event::event(self, e, at, out),
            Msg::NameQuestion { n, id, taken } => {
                out.extend(self.name_question((n, id), &taken, at))
            }
            // The root says so in the thread and ends its turn between the reads of the thread: it
            // writes the error with the name of the profile, and the end of a turn moves the forks
            // and the editor (COMMAND-7).
            Msg::QuestionNotSent { key, why } => out.push(Out::Heard(Heard::NotSent { key, why })),
            Msg::SettleWindow { key, w, h } => out.extend(self.settle_window((key, w, h), at)),
            Msg::SettleTail { key, h } => out.extend(self.settle_tail((key, h), at)),
            Msg::ToggleStep(key) => self.toggle_step(key, at, out),
        }
    }

    /// A message of the chat pane: what the inputs tell goes to the root, and a command of
    /// theirs goes up as a command of the group (COMP-6).
    fn chat_msg(&mut self, msg: ChatMsg, at: At, out: &mut Vec<Out>) {
        out.extend(
            self.chat
                .update(msg, at)
                .into_iter()
                .filter_map(lift::chat_said),
        );
    }
}

impl Agent {
    /// What the image names tell: the link asks the light model or a throwaway session of the
    /// agent, where it sets the name model first (NAMES-12), and forgets the session; a name labels
    /// the chip of the image in the chat input (CLAUDE-37 to CLAUDE-39).
    fn image_said(&mut self, o: images::Out, at: At, out: &mut Vec<Out>) {
        use crate::core::agent::images::{IMAGE_PROMPT, Out as Images};
        use crate::core::shared::agent::{Attachment, Cmd};
        let send = |cmd| Msg::Link(link::Msg::Send(cmd));
        match o {
            // With the naming off, nothing names an image (PROFILE-14).
            Images::AskApi(_) if self.link.naming_off() => {}
            Images::AskApi(path) => {
                let question = link::Question::Image(path.clone());
                self.route(
                    Msg::Link(link::Msg::AskApi {
                        question,
                        prompt: IMAGE_PROMPT.into(),
                        image: Some(path),
                    }),
                    at,
                    out,
                );
            }
            Images::Ask { key, path } => {
                let attach = vec![Attachment::Image(path)];
                self.route(
                    Msg::Link(link::Msg::Throwaway {
                        key,
                        text: IMAGE_PROMPT.into(),
                        attach,
                    }),
                    at,
                    out,
                );
            }
            Images::Forget(key) => self.route(send(Cmd::Forget { key }), at, out),
            Images::Named { path, name } => {
                self.chat_msg(ChatMsg::LabelImage { path, name }, at, out)
            }
        }
    }

    /// The key of the thread of slot `n` of the terminals: an agent session or a fork (FORK-20).
    fn key_of_slot(&self, n: usize) -> String {
        agent::key_of_id(self.cli.zendo_id(n))
    }
}

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
