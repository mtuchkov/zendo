//! The reads of the agent group: the root, the view and the tests read its children; only a
//! message changes them (COMP-11).
use super::Agent;
use crate::core::app::{ChatView, Hold, Threads};
use crate::core::board_link::BoardLink;
use crate::core::jobs::Jobs;
use crate::core::side_chats::SideChats;
use crate::core::titles::Titles;
use crate::core::{names, side_chats};
use std::time::Instant;

impl Agent {
    /// The agent process runs, as far as the link knows (ADR 0008).
    pub fn agent_running(&self) -> bool {
        self.link.running()
    }

    /// The fuse of the board holds the deliveries to zendo session `n` (BOARD-37).
    pub fn board_holds(&self, n: usize) -> bool {
        self.board.holds(n)
    }

    /// zendo has a message board between the sessions (ADR 0021).
    pub fn has_board(&self) -> bool {
        self.board.opened()
    }

    /// The agent told its name; the name stays after the agent goes down (ADR 0008).
    pub fn agent_ready(&self) -> bool {
        self.link.ready()
    }

    /// The agent process runs and has not told its name yet: it starts (ZENDO-2).
    pub fn agent_starts(&self) -> bool {
        self.link.starting()
    }

    /// The name that the agent told.
    pub fn agent_name(&self) -> Option<String> {
        self.link.name()
    }

    /// Why the agent went down.
    pub fn agent_down(&self) -> Option<String> {
        self.link.down()
    }

    /// When zendo asked for the agent process, while it runs and has not told its name (ZENDO-2).
    pub fn agent_waits_since(&self) -> Option<Instant> {
        self.link.waits_since()
    }

    /// The agent takes images in a prompt (CLAUDE-37).
    pub fn takes_images(&self) -> bool {
        self.link.takes_images()
    }

    /// The agent told that it copies no session, so it has no side chats and no forks (ASIDE-6).
    pub fn cannot_fork(&self) -> bool {
        self.link.cannot_fork()
    }

    /// A light model of the names answers (NAMES-15, NAMES-21).
    pub fn light_ready(&self) -> bool {
        self.link.api_ready()
    }

    /// zendo checks the login of the light model, so it does not know yet whether there is one
    /// (NAMES-21).
    pub fn light_pending(&self) -> bool {
        self.link.api_pending()
    }

    /// A question to the light model has no answer yet.
    pub fn asks_light_model(&self) -> bool {
        self.link.asks()
    }

    /// Nothing names a session, a note or an image in this run (PROFILE-14).
    pub fn naming_off(&self) -> bool {
        self.link.naming_off()
    }

    /// A question for the title of the float that opened at `opened` runs: to the light model, or
    /// in the throwaway session of a job (FLOAT-19).
    pub fn asks_title(&self, opened: chrono::DateTime<chrono::Local>) -> bool {
        self.link.asks_title(opened) || self.jobs.asks_title(opened)
    }

    /// Why agent session `s` gets no fork now, as the user reads it; none while one can open: its
    /// tab that shows is a fork, its thread runs in its terminal, the agent copies no session, or
    /// it has the most forks (FORK-9, ASIDE-22).
    pub fn no_fork_why(&self, s: usize) -> Option<&'static str> {
        match () {
            _ if self.sides.shown(s).and_then(side_chats::fork_id).is_some() => {
                Some("a fork has no forks of its own")
            }
            _ if self.cli.running(s) => {
                Some("this thread runs in its terminal: make the fork when it is back in zendo")
            }
            _ if self.link.cannot_fork() => {
                Some("this agent cannot copy a session, so it has no forks")
            }
            _ if self.sides.forks_of(s) >= side_chats::MOST => {
                Some("this agent session has 5 forks: close one first")
            }
            _ => None,
        }
    }

    /// The agent can take a job in the background: it runs, told its name, has no job, and no
    /// input of a recap is read; the jobs know it (WORK-9, ADR 0008).
    pub fn takes_job(&self) -> bool {
        self.jobs.takes_job()
    }

    /// The agent can take the recap of a worktree: it told its name, as the link knows, and has no
    /// job in the background, and no input of a recap is read. It need not be idle (FILES-29).
    pub fn takes_worktree_recap(&self) -> bool {
        self.jobs.has_no_job() && self.link.ready()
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
