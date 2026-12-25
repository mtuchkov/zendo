//! The reads of the agent group: the root, the view and the tests read its children; only a
//! message changes them (COMP-11).
use super::Agent;
use super::hold::{HOLD_AGAIN, Hold};
use super::transcript::Threads;
use crate::core::agent::board_link::BoardLink;
use crate::core::agent::jobs::Jobs;
use crate::core::agent::side_chats::SideChats;
use crate::core::agent::titles::Titles;
use crate::core::agent::transcript::ChatView;
use crate::core::agent::{meta, names};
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
        self.link.view().starting
    }

    /// The name that the agent told.
    pub fn agent_name(&self) -> Option<String> {
        self.link.view().name
    }

    /// Why the agent went down.
    pub fn agent_down(&self) -> Option<String> {
        self.link.view().down
    }

    /// When zendo asked for the agent process, while it runs and has not told its name (ZENDO-2).
    pub fn agent_waits_since(&self) -> Option<Instant> {
        self.link.view().waits_since
    }

    /// The agent takes images in a prompt (CLAUDE-37).
    pub fn takes_images(&self) -> bool {
        self.link.takes_images()
    }

    /// The agent told that it copies no session, so it has no side chats and no forks (ASIDE-6).
    pub fn cannot_fork(&self) -> bool {
        self.link.cannot_fork()
    }

    /// A light model of the names answers (NAMES-15, NAMES-21). Only the tests read it: the group
    /// decides with it when it settles.
    #[cfg(test)]
    pub fn light_ready(&self) -> bool {
        self.link.api_ready()
    }

    /// zendo checks the login of the light model, so it does not know yet whether there is one
    /// (NAMES-21). Only the tests read it: the group decides with it (`asks::name_waits`).
    #[cfg(test)]
    pub fn light_pending(&self) -> bool {
        self.link.api_pending()
    }

    /// A question to the light model has no answer yet. The tests of the program wait for it
    /// (`tests/`), so it is no `cfg(test)` read.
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

    /// The agent can take a job in the background: it runs, told its name, has no job, and no
    /// input of a recap is read; the jobs know it (WORK-9, ADR 0008). The group decides with it
    /// when it settles.
    pub(super) fn takes_job(&self) -> bool {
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

    /// The agent can take a job, and answers in no chat thread (WORK-2). The group decides with it
    /// when it settles, and for the time of an automatic recap.
    pub(super) fn idle(&self) -> bool {
        self.takes_job() && !self.answers()
    }

    /// Whether the markdown text `text` lacks a title, or front matter but in a note (`note`): its
    /// file waits for the agent after write mode (NOTE-22, NOTE-23).
    pub fn lacks_meta(text: &str, note: bool) -> bool {
        meta::needs(text, note).is_some()
    }

    /// The agent writes the recap of the file `rel` now, which the heads of the recap show
    /// (WORK-9).
    pub fn writes_recap_of(&self, rel: &str) -> bool {
        self.jobs.writes_recap_of(rel)
    }

    /// The time at which an automatic recap can start, while the agent is idle; none while the
    /// automatic recaps are off (WORK-2, WORK-10, WORK-18).
    pub fn recap_at(&self, now: Instant) -> Option<Instant> {
        self.idle().then(|| self.jobs.recap_at(now)).flatten()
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

    /// The time from which a second `ctrl-o` holds again after a stop: the screen wakes then
    /// (HANDOFF-1, VIEW-9).
    pub fn hold_again_at(&self) -> Option<Instant> {
        let stopped = self.hold.as_ref().and_then(Hold::stopped)?;
        Some(stopped + HOLD_AGAIN)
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
