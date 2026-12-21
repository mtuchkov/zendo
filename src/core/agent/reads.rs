//! The reads of the agent group: the root, the view and the tests read its children; only a
//! message changes them (COMP-11).
use super::Agent;
use crate::core::app::{BoardLink, ChatView, Hold, Terminals, Threads};
use crate::core::chat_input::ChatPane;
use crate::core::jobs::Jobs;
use crate::core::link;
use crate::core::names;
use crate::core::side_chats::SideChats;
use crate::core::titles::Titles;
use std::time::Instant;

impl Agent {
    /// What the root and the screen read of the link to the agent (VIEW-1).
    pub fn link_view(&self) -> link::View<'_> {
        self.link.view()
    }

    /// A question to the light model for the title of the float that opened at `opened` has no
    /// answer yet (FLOAT-19).
    pub fn title_asked(&self, opened: chrono::DateTime<chrono::Local>) -> bool {
        let asks = self.link.view().asks;
        asks.iter()
            .any(|q| matches!(q, link::Question::Title { opened: o, .. } if *o == opened))
    }

    /// The agent can take a job in the background: it runs, told its name, has no job, and no
    /// input of a recap is read; the jobs know it (WORK-9, ADR 0008).
    pub fn takes_job(&self) -> bool {
        self.jobs.takes_job()
    }

    /// The agent can take the recap of a worktree: it told its name, as the link knows, and has no
    /// job in the background, and no input of a recap is read. It need not be idle (FILES-29).
    pub fn takes_worktree_recap(&self) -> bool {
        self.jobs.has_no_job() && self.link.view().ready
    }

    /// The agent answers in a chat thread.
    pub fn answers(&self) -> bool {
        self.threads.any_busy()
    }

    /// The agent can take a job, and answers in no chat thread (WORK-2).
    pub fn idle(&self) -> bool {
        self.takes_job() && !self.answers()
    }

    /// The agent writes the recap of the file `rel` now, which the heads of the recap show
    /// (WORK-9).
    pub fn writes_recap_of(&self, rel: &str) -> bool {
        self.jobs.writes_recap_of(rel)
    }

    /// The time at which an automatic recap can start; none while they are off (WORK-10,
    /// WORK-18).
    pub fn recap_at(&self, now: Instant) -> Option<Instant> {
        self.jobs.recap_at(now)
    }

    /// The chat threads: their items, turns and queues.
    pub fn threads(&self) -> &Threads {
        &self.threads
    }

    /// The view of the chat pane.
    pub fn view(&self) -> &ChatView {
        &self.view
    }

    /// The Claude Code sessions of the agent sessions.
    pub fn cli(&self) -> &Terminals {
        &self.cli
    }

    /// The chat input of each agent session.
    pub fn chat(&self) -> &ChatPane {
        &self.chat
    }

    /// The message board between the sessions.
    pub fn board(&self) -> &BoardLink {
        &self.board
    }

    /// The session view that waits for the end of a turn (HANDOFF-1).
    pub fn hold(&self) -> Option<&Hold> {
        self.hold.as_ref()
    }

    /// The questions for the names of the agent sessions (NAMES-10).
    pub fn names(&self) -> &names::Names {
        &self.names
    }

    /// The closed floats and the questions for their titles (FLOAT-19).
    pub fn titles(&self) -> &Titles {
        &self.titles
    }

    /// The job of the agent in the background, and what waits for it.
    pub fn jobs(&self) -> &Jobs {
        &self.jobs
    }

    /// The side chats and the forks of the agent sessions (ASIDE, FORK).
    pub fn sides(&self) -> &SideChats {
        &self.sides
    }
}
