//! The messages of the chat threads, built here, so that the agent group names no message of the
//! transcript, a child of the conversation (COMP-2, COMP-5).
use super::Msg;
use super::transcript::{Choice, Msg as T};
use crate::core::shared::agent::{SteerOutcome, Steering, Way};
use crate::core::shared::session::Message;
use crate::core::shared::{Item, Outgoing};
use std::time::Instant;

impl Msg {
    /// The item `item` goes into the thread `key`.
    pub(in crate::core::agent) fn thread_item(key: String, item: Item) -> Msg {
        Msg::Transcript(T::Item { key, item })
    }

    /// The thread `key` has the Claude session `id`, resumed or new.
    pub(in crate::core::agent) fn thread_session(key: String, id: String, resumed: bool) -> Msg {
        Msg::Transcript(T::Session { key, id, resumed })
    }

    /// The question `out` goes into the thread `key`: now, or into its queue while a turn runs.
    pub(in crate::core::agent) fn thread_ask(key: String, out: Outgoing) -> Msg {
        Msg::thread_ask_by(key, out, Way::Later)
    }

    /// The question `out` goes into the thread `key`, sent the way `way` (INTER-1, CLAUDE-66).
    pub(in crate::core::agent) fn thread_ask_by(key: String, out: Outgoing, way: Way) -> Msg {
        Msg::Transcript(T::Ask { key, out, way })
    }

    /// `chat.steer_now` on an empty input in the thread `key` (INTER-7).
    pub(in crate::core::agent) fn thread_steer_now(key: String) -> Msg {
        Msg::Transcript(T::SteerNow { key })
    }

    /// What the agent can do with a message during a turn (INTER-1).
    pub(in crate::core::agent) fn thread_steering(kind: Steering) -> Msg {
        Msg::Transcript(T::Steering(kind))
    }

    /// The answer `outcome` to the steering request `ticket` of the thread `key` (COMP-6).
    pub(in crate::core::agent) fn thread_steered(
        key: String,
        ticket: String,
        outcome: SteerOutcome,
    ) -> Msg {
        Msg::Transcript(T::Steered {
            key,
            ticket,
            outcome,
        })
    }

    /// The adapter of zendo handed the messages `ids` of the thread `key` over (INTER-6).
    pub(in crate::core::agent) fn thread_handed_over(key: String, ids: Vec<String>) -> Msg {
        Msg::Transcript(T::HandedOver { key, ids })
    }

    /// The adapter of zendo dropped the messages `ids` of the thread `key` (CLAUDE-75).
    pub(in crate::core::agent) fn thread_dropped(key: String, ids: Vec<String>) -> Msg {
        Msg::Transcript(T::Dropped { key, ids })
    }

    /// The time is `at`: a steering request with no answer within its time is overdue (FAIL-1).
    pub(in crate::core::agent) fn steer_tick(at: Instant) -> Msg {
        Msg::Transcript(T::SteerTick(at))
    }

    /// The browse of the history left the message `text` of the thread `key` (INTER-14).
    pub(in crate::core::agent) fn thread_give_back(key: String, text: String) -> Msg {
        Msg::Transcript(T::GiveBack { key, text })
    }

    /// The user stopped the turn of the thread `key` (CLAUDE-34, HANDOFF-4).
    pub(in crate::core::agent) fn thread_stopping(key: String) -> Msg {
        Msg::Transcript(T::Stopping(key))
    }

    /// The user brought the message `text` of the thread `key` back with `up` (INTER-14).
    pub(in crate::core::agent) fn thread_take_back(key: String, text: String) -> Msg {
        Msg::Transcript(T::TakeBack { key, text })
    }

    /// The question `out` goes to the agent in the thread `key`, whose Claude session is `known`.
    pub(in crate::core::agent) fn thread_send(
        key: String,
        out: Outgoing,
        known: Option<String>,
    ) -> Msg {
        Msg::Transcript(T::Send { key, out, known })
    }

    /// The first question `out` of the tab `key` shows while its fork is made (ASIDE-1, FORK-13).
    pub(in crate::core::agent) fn thread_hold(key: String, out: Outgoing) -> Msg {
        Msg::Transcript(T::Hold { key, out })
    }

    /// The question that the tab `key` held went to the agent as `text` (FORK-25).
    pub(in crate::core::agent) fn thread_said(key: String, text: String) -> Msg {
        Msg::Transcript(T::Said { key, text })
    }

    /// The text `sent` went to Claude Code in the thread `key`; the thread shows `shown`, with the
    /// line `info` (SESSIONS-4).
    pub(in crate::core::agent) fn thread_to_cli(
        key: String,
        sent: String,
        shown: String,
        info: Option<String>,
    ) -> Msg {
        Msg::Transcript(T::ToCli {
            key,
            sent,
            shown,
            info,
        })
    }

    /// A message of Claude Code for the thread `key` (SESSIONS-13).
    pub(in crate::core::agent) fn thread_cli(key: String, message: Message) -> Msg {
        Msg::Transcript(T::Cli { key, message })
    }

    /// The thread `key` opens: the agent loads its session.
    pub(in crate::core::agent) fn thread_open(key: String) -> Msg {
        Msg::Transcript(T::Open(key))
    }

    /// The questions of the queue of the thread `key` leave it (CLAUDE-47).
    pub(in crate::core::agent) fn thread_take_queue(key: String) -> Msg {
        Msg::Transcript(T::TakeQueue(key))
    }

    /// Claude Code started the Claude session `id` in the thread `key`; `clear`: a new thread.
    pub(in crate::core::agent) fn thread_started(key: String, id: String, clear: bool) -> Msg {
        Msg::Transcript(T::Started { key, id, clear })
    }

    /// The thread `key` goes.
    pub(in crate::core::agent) fn thread_remove(key: String) -> Msg {
        Msg::Transcript(T::Remove(key))
    }

    /// The turn of the thread `key` ended with `stop`; `held`: a session view waits for it.
    pub(in crate::core::agent) fn thread_turn_end(key: String, stop: String, held: bool) -> Msg {
        Msg::Transcript(T::TurnEnd { key, stop, held })
    }

    /// The agent process ended: each thread ends its turn.
    pub(in crate::core::agent) fn threads_exited() -> Msg {
        Msg::Transcript(T::Exited)
    }

    /// The thread `old` is the thread `new` now: its file moved.
    pub(in crate::core::agent) fn thread_rename(old: String, new: String) -> Msg {
        Msg::Transcript(T::Rename { old, new })
    }

    /// The thread `key` starts again with no session; `keep_queue`: its queue stays.
    pub(in crate::core::agent) fn thread_fresh(key: String, keep_queue: bool) -> Msg {
        Msg::Transcript(T::Fresh { key, keep_queue })
    }

    /// The next question of the queue of the thread `key` goes.
    pub(in crate::core::agent) fn thread_next(key: String) -> Msg {
        Msg::Transcript(T::Next(key))
    }

    /// The cursor of the question that waits in the thread `key` goes up, or down with `down`
    /// (ACT-5).
    pub(in crate::core::agent) fn question_move(key: String, down: bool) -> Msg {
        let choice = if down { Choice::Down } else { Choice::Up };
        Msg::Transcript(T::Choose { key, choice })
    }

    /// The choice under the cursor of the question in the thread `key` goes in or out (ACT-5).
    pub(in crate::core::agent) fn question_toggle(key: String) -> Msg {
        let choice = Choice::Toggle;
        Msg::Transcript(T::Choose { key, choice })
    }

    /// The own text `text`, else the choice under the cursor, answers the question in the thread
    /// `key` (ACT-5, ACT-11).
    pub(in crate::core::agent) fn question_answer(key: String, text: String) -> Msg {
        let choice = Choice::Answer(text);
        Msg::Transcript(T::Choose { key, choice })
    }

    /// The question in the thread `key` is cancelled: the turn stops (ACT-4).
    pub(in crate::core::agent) fn question_cancel(key: String) -> Msg {
        let choice = Choice::Cancel;
        Msg::Transcript(T::Choose { key, choice })
    }

    /// The thread `to` shows the history of the thread `from` as it is now (FORK-1, FORK-24).
    pub(in crate::core::agent) fn thread_share(from: String, to: String) -> Msg {
        Msg::Transcript(T::Share { from, to })
    }

    /// The first question `question` of the tab `key` leaves its thread: the fork was not made.
    pub(in crate::core::agent) fn thread_unsend(key: String, question: String) -> Msg {
        Msg::Transcript(T::Unsend { key, question })
    }

    /// The thread `key` forgets its Claude session (ASIDE-24).
    pub(in crate::core::agent) fn thread_unsession(key: String) -> Msg {
        Msg::Transcript(T::Unsession(key))
    }

    /// The file of a step at `place`, at `line`, opens (INTER-2).
    pub(in crate::core::agent) fn open_step_file(place: String, line: Option<u32>) -> Msg {
        Msg::Transcript(T::OpenStepFile { place, line })
    }
}
