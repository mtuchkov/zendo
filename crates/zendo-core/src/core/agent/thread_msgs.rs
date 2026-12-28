//! What the root tells the chat threads, built here, so that the root names no message of the
//! transcript, a child of the group (COMP-2, COMP-5).
use super::Msg;
use super::conversation;
use crate::core::shared::agent::Way;
use crate::core::shared::session::Message;
use crate::core::shared::{Item, Outgoing};
use std::time::Instant;

impl Msg {
    /// The item `item` goes into the thread `key`.
    pub fn thread_item(key: String, item: Item) -> Msg {
        Msg::Conversation(conversation::Msg::thread_item(key, item))
    }

    /// The thread `key` has the Claude session `id`, resumed or new.
    pub fn thread_session(key: String, id: String, resumed: bool) -> Msg {
        Msg::Conversation(conversation::Msg::thread_session(key, id, resumed))
    }

    /// The question `out` goes into the thread `key`: now, or into its queue while a turn runs.
    pub fn thread_ask(key: String, out: Outgoing) -> Msg {
        Msg::Conversation(conversation::Msg::thread_ask(key, out))
    }

    /// The question `out` goes into the thread `key`, sent the way `way` (INTER-1, CLAUDE-66).
    pub fn thread_ask_by(key: String, out: Outgoing, way: Way) -> Msg {
        Msg::Conversation(conversation::Msg::thread_ask_by(key, out, way))
    }

    /// `chat.steer_now` on an empty input in the thread `key` (INTER-7).
    pub fn thread_steer_now(key: String) -> Msg {
        Msg::Conversation(conversation::Msg::thread_steer_now(key))
    }

    /// The time is `at`: a steering request with no answer within its time is overdue (FAIL-1).
    pub fn steer_tick(at: Instant) -> Msg {
        Msg::Conversation(conversation::Msg::steer_tick(at))
    }

    /// The browse of the history left the message `text` of the thread `key` (INTER-14).
    pub fn thread_give_back(key: String, text: String) -> Msg {
        Msg::Conversation(conversation::Msg::thread_give_back(key, text))
    }

    /// The user stopped the turn of the thread `key` (CLAUDE-34).
    pub fn thread_stopping(key: String) -> Msg {
        Msg::Conversation(conversation::Msg::thread_stopping(key))
    }

    /// The user brought the message `text` of the thread `key` back with `up` (INTER-14).
    pub fn thread_take_back(key: String, text: String) -> Msg {
        Msg::Conversation(conversation::Msg::thread_take_back(key, text))
    }

    /// The question `out` goes to the agent in the thread `key`, whose Claude session is `known`.
    pub fn thread_send(key: String, out: Outgoing, known: Option<String>) -> Msg {
        Msg::Conversation(conversation::Msg::thread_send(key, out, known))
    }

    /// The first question `out` of the tab `key` shows while its fork is made (ASIDE-1, FORK-13).
    pub fn thread_hold(key: String, out: Outgoing) -> Msg {
        Msg::Conversation(conversation::Msg::thread_hold(key, out))
    }

    /// The question that the tab `key` held went to the agent as `text`, with its boundary: a copy
    /// of its session ends with it (FORK-25).
    pub fn thread_said(key: String, text: String) -> Msg {
        Msg::Conversation(conversation::Msg::thread_said(key, text))
    }

    /// The text `sent` went to Claude Code in the thread `key`; the thread shows `shown`, with the
    /// line `info` (SESSIONS-4).
    pub fn thread_to_cli(key: String, sent: String, shown: String, info: Option<String>) -> Msg {
        Msg::Conversation(conversation::Msg::thread_to_cli(key, sent, shown, info))
    }

    /// A message of Claude Code for the thread `key` (SESSIONS-13).
    pub fn thread_cli(key: String, message: Message) -> Msg {
        Msg::Conversation(conversation::Msg::thread_cli(key, message))
    }

    /// The thread `key` opens: the agent loads its session.
    pub fn thread_open(key: String) -> Msg {
        Msg::Conversation(conversation::Msg::thread_open(key))
    }

    /// The questions of the queue of the thread `key` leave it (CLAUDE-47).
    pub fn thread_take_queue(key: String) -> Msg {
        Msg::Conversation(conversation::Msg::thread_take_queue(key))
    }

    /// Claude Code started the Claude session `id` in the thread `key`; `clear`: a new thread.
    pub fn thread_started(key: String, id: String, clear: bool) -> Msg {
        Msg::Conversation(conversation::Msg::thread_started(key, id, clear))
    }

    /// The thread `key` goes.
    pub fn thread_remove(key: String) -> Msg {
        Msg::Conversation(conversation::Msg::thread_remove(key))
    }

    /// The turn of the thread `key` ended with `stop`; `held`: a session view waits for it.
    pub fn thread_turn_end(key: String, stop: String, held: bool) -> Msg {
        Msg::Conversation(conversation::Msg::thread_turn_end(key, stop, held))
    }

    /// The agent process ended: each thread ends its turn.
    pub fn threads_exited() -> Msg {
        Msg::Conversation(conversation::Msg::threads_exited())
    }

    /// The thread `old` is the thread `new` now: its file moved.
    pub fn thread_rename(old: String, new: String) -> Msg {
        Msg::Conversation(conversation::Msg::thread_rename(old, new))
    }

    /// The thread `key` starts again with no session; `keep_queue`: its queue stays.
    pub fn thread_fresh(key: String, keep_queue: bool) -> Msg {
        Msg::Conversation(conversation::Msg::thread_fresh(key, keep_queue))
    }

    /// The next question of the queue of the thread `key` goes.
    pub fn thread_next(key: String) -> Msg {
        Msg::Conversation(conversation::Msg::thread_next(key))
    }

    /// The cursor of the question that waits in the thread `key` goes up, or down with `down`
    /// (ACT-5).
    pub fn question_move(key: String, down: bool) -> Msg {
        Msg::Conversation(conversation::Msg::question_move(key, down))
    }

    /// The choice under the cursor of the question in the thread `key` goes in or out (ACT-5).
    pub fn question_toggle(key: String) -> Msg {
        Msg::Conversation(conversation::Msg::question_toggle(key))
    }

    /// The own text `text`, else the choice under the cursor, answers the question in the thread
    /// `key` (ACT-5, ACT-11).
    pub fn question_answer(key: String, text: String) -> Msg {
        Msg::Conversation(conversation::Msg::question_answer(key, text))
    }

    /// The question in the thread `key` is cancelled: the turn stops (ACT-4).
    pub fn question_cancel(key: String) -> Msg {
        Msg::Conversation(conversation::Msg::question_cancel(key))
    }

    /// The thread `to` shows the history of the thread `from` as it is now (FORK-1, FORK-24).
    pub fn thread_share(from: String, to: String) -> Msg {
        Msg::Conversation(conversation::Msg::thread_share(from, to))
    }

    /// The first question `question` of the tab `key` leaves its thread: the fork was not made.
    pub fn thread_unsend(key: String, question: String) -> Msg {
        Msg::Conversation(conversation::Msg::thread_unsend(key, question))
    }

    /// The thread `key` forgets its Claude session (ASIDE-24).
    pub fn thread_unsession(key: String) -> Msg {
        Msg::Conversation(conversation::Msg::thread_unsession(key))
    }

    /// The file of a step at `place`, at `line`, opens (INTER-2).
    pub fn open_step_file(place: String, line: Option<u32>) -> Msg {
        Msg::Conversation(conversation::Msg::open_step_file(place, line))
    }
}

#[cfg(test)]
#[path = "thread_msgs_tests.rs"]
mod tests;
