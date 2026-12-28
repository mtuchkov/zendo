//! The reads of the agent group: the root, the view and the tests read its children; only a
//! message changes them (COMP-11).
use super::Agent;
use super::conversation::Threads;
use crate::core::shared::Ask;
use crate::core::shared::agent::Held;
use crate::core::shared::agent::Review;
use std::time::Instant;

impl Agent {
    /// The agent process runs, as far as the link knows (ADR 0008).
    pub fn agent_running(&self) -> bool {
        self.connection.running()
    }

    /// The fuse of the board holds the deliveries to zendo session `n` (BOARD-37).
    pub fn board_holds(&self, n: usize) -> bool {
        self.sessions.board_holds(n)
    }

    /// zendo has a message board between the sessions (ADR 0021).
    pub fn has_board(&self) -> bool {
        self.sessions.has_board()
    }

    /// The agent told its name; the name stays after the agent goes down (ADR 0008).
    pub fn agent_ready(&self) -> bool {
        self.connection.ready()
    }

    /// The agent process runs and has not told its name yet: it starts (ZENDO-2).
    pub fn agent_starts(&self) -> bool {
        self.connection.view().starting
    }

    /// The name that the agent told.
    pub fn agent_name(&self) -> Option<String> {
        self.connection.view().name
    }

    /// Why the agent went down.
    pub fn agent_down(&self) -> Option<String> {
        self.connection.view().down
    }

    /// When zendo asked for the agent process, while it runs and has not told its name (ZENDO-2).
    pub fn agent_waits_since(&self) -> Option<Instant> {
        self.connection.view().waits_since
    }

    /// The agent takes images in a prompt (CLAUDE-37).
    pub fn takes_images(&self) -> bool {
        self.connection.takes_images()
    }

    /// The agent takes start instructions; false until it is ready (CLAUDE-84).
    pub fn takes_instructions(&self) -> bool {
        self.connection.takes_instructions()
    }

    /// The agent told that it copies no session, so it has no side chats and no forks (ASIDE-6).
    /// The group keeps what the connection told (`connection::Out::Forks`).
    pub fn cannot_fork(&self) -> bool {
        self.cannot_fork
    }

    /// A light model of the names answers (NAMES-15, NAMES-21). Only the tests read it: the group
    /// decides with it when it settles.
    #[cfg(test)]
    pub fn light_ready(&self) -> bool {
        self.api_ready
    }

    /// zendo checks the login of the light model, so it does not know yet whether there is one
    /// (NAMES-21). Only the tests read it: the sessions decide with it (`Sessions::update`).
    #[cfg(test)]
    pub fn light_pending(&self) -> bool {
        self.api_pending
    }

    /// A question to the light model has no answer yet. The tests of the program wait for it
    /// (`tests/`), so it is no `cfg(test)` read.
    pub fn asks_light_model(&self) -> bool {
        self.connection.asks()
    }

    /// Nothing names a session, a note or an image in this run (PROFILE-14).
    pub fn naming_off(&self) -> bool {
        self.naming_off
    }

    /// A question for the title of the float that opened at `opened` runs: to the light model, or
    /// in the throwaway session of a job (FLOAT-19).
    pub fn asks_title(&self, opened: chrono::DateTime<chrono::Local>) -> bool {
        self.connection.asks_title(opened) || self.work.asks_title(opened)
    }

    /// The agent can take a job in the background: it runs, told its name, has no job, and no
    /// input of a recap is read; the group keeps what the work told (`work::Out::TakesJob`)
    /// (WORK-9, ADR 0008). The group decides with it when it settles.
    pub(super) fn takes_job(&self) -> bool {
        self.takes_job
    }

    /// The agent can take the recap of a worktree: it told its name, as the link knows, and has no
    /// job in the background, and no input of a recap is read. It need not be idle (FILES-29).
    pub fn takes_worktree_recap(&self) -> bool {
        self.work.has_no_job() && self.connection.ready()
    }

    /// The agent answers in a chat thread.
    pub fn answers(&self) -> bool {
        self.conversation.answers()
    }

    /// The agent can take a job, and answers in no chat thread (WORK-2). The group decides with it
    /// when it settles, and for the time of an automatic recap.
    pub(super) fn idle(&self) -> bool {
        self.takes_job() && !self.answers()
    }

    /// The agent writes the recap of the file `rel` now, which the heads of the recap show
    /// (WORK-9).
    pub fn writes_recap_of(&self, rel: &str) -> bool {
        self.work.writes_recap_of(rel)
    }

    /// The time at which an automatic recap can start, while the agent is idle; none while the
    /// automatic recaps are off (WORK-2, WORK-10, WORK-18).
    pub fn recap_at(&self, now: Instant) -> Option<Instant> {
        self.idle().then(|| self.work.recap_at(now)).flatten()
    }

    /// The chat threads: their items, turns and queues.
    pub fn threads(&self) -> &Threads {
        self.conversation.threads()
    }

    /// The question that the thread `key` asks, while one waits for the user (ACT-5).
    pub(super) fn asking(&self, key: &str) -> Option<&Ask> {
        self.conversation.asking(key)
    }

    /// Questions of the thread `key` wait in its queue (CLAUDE-66).
    pub(super) fn queued(&self, key: &str) -> bool {
        self.conversation.queued(key)
    }

    /// The last question of the user in the thread `key`.
    pub(super) fn last_question(&self, key: &str) -> Option<String> {
        self.conversation.last_question(key)
    }

    /// The Claude session of the thread `key`, while it has one.
    pub(super) fn thread_session(&self, key: &str) -> Option<String> {
        self.conversation.thread_session(key)
    }

    /// The session view that waits for the end of a turn (HANDOFF-1).
    pub fn hold(&self) -> Option<Held> {
        self.conversation.hold()
    }

    /// The time from which a second `ctrl-o` holds again after a stop: the screen wakes then
    /// (HANDOFF-1, VIEW-9).
    pub fn hold_again_at(&self) -> Option<Instant> {
        self.conversation.hold_again_at()
    }

    /// The size of the conversation of Claude session `id` at the last question for its name
    /// (NAMES-10).
    pub fn name_asked(&self, id: &str) -> Option<usize> {
        self.sessions.name_asked(id)
    }

    /// The time at which a turn of Claude session `id` that runs since `busy` is long enough for
    /// the next question for its name; none before the first question (NAMES-10).
    pub fn name_next_at(&self, id: &str, busy: Instant) -> Option<Instant> {
        self.sessions.name_next_at(id, busy)
    }

    /// A closed float waits for its title, or a question for one waits (FLOAT-19).
    pub fn titles_wait(&self) -> bool {
        self.work.titles_wait()
    }

    /// The float that opened at `opened`, with the text `text`, waits for a title (FLOAT-18).
    pub fn title_live(&self, opened: chrono::DateTime<chrono::Local>, text: &str) -> bool {
        self.work.title_live(opened, text)
    }

    /// The note of the float that opened at `opened` keeps the name of its file (SPEC-7).
    pub fn title_keeps_name(&self, opened: chrono::DateTime<chrono::Local>) -> bool {
        self.work.title_keeps_name(opened)
    }

    /// The agent reads the file `rel` for its review: the review waits for the agent, or its job
    /// runs; the head of the file says so (WORK-13).
    pub fn reads_for_review(&self, rel: &str) -> bool {
        self.work.reads_for_review(rel)
    }

    /// The review of the file `rel`, while it shows: its summary and its confusing lines (WORK-13).
    pub fn review_of(&self, rel: &str) -> Option<&Review> {
        self.work.review_of(rel)
    }
}

#[cfg(test)]
#[path = "reads_tests.rs"]
mod tests;
