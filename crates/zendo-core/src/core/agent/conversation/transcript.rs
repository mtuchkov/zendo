//! The events of the agent in the chat threads, as a component (COMP-1, COMP-4; ADR 0008): the
//! messages, the thoughts, the tool calls and the end of a turn change the transcript of their
//! thread. The parent routes the events of the throwaway sessions elsewhere, answers the agent,
//! keeps the session IDs and starts the next message of the queue (COMP-7).
use crate::core::shared::agent::{
    Attachment, Pick, Priority, SteerOutcome, SteerText, Steering, ToolState, Way, ZendoMeta,
};
use crate::core::shared::session::Message;
use crate::core::shared::{At, Item, Outgoing, ToolUse};
use std::{ops::Range, path::PathBuf, time::Instant};
mod chat_view;
mod frozen;
pub(in crate::core::agent) mod laid;
pub(in crate::core::agent) mod lay;
pub use chat_view::{ChatView, Drawn, Msg as ViewMsg, Out as ViewOut};
pub use frozen::{Frozen, Msg as FrozenMsg};
pub use shown::Shown;
mod shown;
mod thread;
mod threads;
pub use thread::Thread;
pub use threads::Threads;

/// A message of the transcript: an event of the agent for the thread `key`. The time of an event
/// is the time of the update that it comes with (MSG-3).
#[derive(Clone, Debug)]
pub enum Msg {
    /// A turn of the thread runs, and an event of it came (ACT-2).
    News { key: String },
    /// The question of the user, as the agent tells it.
    User { key: String, text: String },
    /// A part of the answer of the agent.
    Text { key: String, text: String },
    /// The agent thinks.
    Thought { key: String },
    /// An earlier message of a resumed session.
    Replay {
        key: String,
        user: bool,
        text: String,
    },
    /// The thread has the Claude session `id`; `resumed`: an earlier one.
    Session {
        key: String,
        id: String,
        resumed: bool,
    },
    /// A tool call, new or an update of a known one.
    Tool { key: String, tool: ToolUse },
    /// An item that tells something: a blocked command, an error.
    Item { key: String, item: Item },
    /// The turn ended with `stop`. `held`: the hold of the turn waits for its end.
    TurnEnd {
        key: String,
        stop: String,
        held: bool,
    },
    /// The agent process ended: no turn runs.
    Exited,
    /// The user asks `out` in the thread, sent the way `way`: while a turn runs, it waits in the
    /// queue (CLAUDE-66), goes to an agent that can steer (INTER-1), or waits in zendo (INTER-8).
    Ask {
        key: String,
        out: Outgoing,
        way: Way,
    },
    /// `chat.steer_now` on an empty input: the agent gets at once all that waits (INTER-7).
    SteerNow { key: String },
    /// What the agent can do with a message during a turn (INTER-1, CLAUDE-78).
    Steering(Steering),
    /// The answer of the agent to the steering request `ticket` (COMP-6, TICKET-1).
    Steered {
        key: String,
        ticket: String,
        outcome: SteerOutcome,
    },
    /// The adapter of zendo handed the messages `ids` to the agent (INTER-6).
    HandedOver { key: String, ids: Vec<String> },
    /// The adapter of zendo dropped the held messages `ids`; the end of the turn comes next
    /// (CLAUDE-75).
    Dropped { key: String, ids: Vec<String> },
    /// The time is `at`: a steering request with no answer within its time is overdue (FAIL-1).
    SteerTick(Instant),
    /// The user brought the message `text` back into the input with `up` (INTER-14).
    TakeBack { key: String, text: String },
    /// The browse of the history left the message `text`: it waits again (INTER-14).
    GiveBack { key: String, text: String },
    /// The user stopped the turn of the thread `key`: its end puts back what the agent did not
    /// read, also when the agent ends it as a normal end (CLAUDE-34, HANDOFF-4).
    Stopping(String),
    /// `out` goes to the agent now: the thread shows it and its turn runs. `known`: the session
    /// of the thread that the repository keeps, to resume (CLAUDE-5).
    Send {
        key: String,
        out: Outgoing,
        known: Option<String>,
    },
    /// `out` shows in the thread of a tab and its turn runs, but its prompt waits for the fork of
    /// the thread (ASIDE-1, FORK-13).
    Hold { key: String, out: Outgoing },
    /// The question that the thread of a tab held went to the agent as `text`, with its boundary
    /// (FORK-25).
    Said { key: String, text: String },
    /// The thread forgets its session: its next question makes a new one (ASIDE-24).
    Unsession(String),
    /// The thread `to` shows the history of the thread `from` as it is now before its own items,
    /// in the place of the one that it showed: the items of the turns that ended and the question
    /// of a turn that runs, shared, not copied (FORK-1, FORK-13, FORK-24).
    Share { from: String, to: String },
    /// The first question of a tab leaves its thread, which waits no more; it and the questions of
    /// its queue go back (ASIDE-18).
    Unsend { key: String, question: String },
    /// A message of the Claude Code session of the thread (CLIMSG-1, CLIMSG-8, CLIMSG-9).
    Cli { key: String, message: Message },
    /// The chat sent `shown` to the Claude Code session of the thread, as `sent`; `info`: the
    /// thread says that Claude Code queues it (SESSIONS-4, BOARD-2).
    ToCli {
        key: String,
        sent: String,
        shown: String,
        info: Option<String>,
    },
    /// The thread goes: its session ended, or its file.
    Remove(String),
    /// A new thread in the place of `key`; `keep_queue`: the questions that wait go with it
    /// (HISTORY-2, HISTORY-10).
    Fresh { key: String, keep_queue: bool },
    /// The next question of the queue goes now.
    Next(String),
    /// The questions of the queue go back into the chat input.
    TakeQueue(String),
    /// Open the session of the thread before its first question.
    Open(String),
    /// Claude Code started the Claude session `id` in the thread; `clear`: a new conversation
    /// (NAMES-4, NAMES-7).
    Started {
        key: String,
        id: String,
        clear: bool,
    },
    /// The turn did not stop in time: the thread ends it, and its late messages do not show
    /// (HANDOFF-6).
    Late { key: String },
    /// The late turn of the thread ended: it takes messages again (HANDOFF-6).
    Undrop(String),
    /// The question of the agent that waits in the thread takes `choice` (ACT-4, ACT-5).
    Choose { key: String, choice: Choice },
    /// A step of the item `item` opens or closes; none: all steps of the run (INTER-2).
    Step {
        key: String,
        item: usize,
        step: Option<usize>,
    },
    /// The file `place` of a step opens at its `line`, as a click on it opens it (INTER-9): the
    /// parent reads it. A step of a test with no click (decision D3 of #188).
    OpenStepFile { place: String, line: Option<u32> },
    /// The thread of the file `old` is the thread of `new` now.
    Rename { old: String, new: String },
    /// A cycle of the chat pane, `width` wide, that shows the thread `key`: its laid rows follow
    /// its items at that width, and a part of the items whose count is a guess is counted
    /// (MODEL-7, BUDGET-1).
    Fit { key: String, width: usize },
    /// The same when the rows of the thread `key` are of another width, or while the transcript
    /// holds its rows (`hold`): a thread with no rows gets them with a fit (MODEL-7, PANES-51).
    Refit {
        key: String,
        width: usize,
        hold: bool,
    },
    /// The items of the thread `key` with a row in `rows` are laid, and the sums of the rows
    /// follow their counts (MODEL-7, VIEW-4).
    Settle { key: String, rows: Range<usize> },
    /// Lay the items of the window of the thread `key`, `w` wide, in a view of `h` rows, and of a
    /// screen around it, in rounds until no row moves; the rounds take it with the view of the
    /// chat pane (`rounds::update`, LAYOUT-3, PANES-58, PANES-60).
    SettleWindow { key: String, w: usize, h: usize },
    /// Lay the items of the last `h` rows of the thread `key`, in rounds until no row moves; the
    /// rounds take it (`rounds::update`, HANDOFF-1).
    SettleTail { key: String, h: usize },
    /// The bytes of the items that a cycle of the thread `key` counts, for a test.
    #[cfg(test)]
    Budget { key: String, bytes: usize },
    /// The rows that the thread `key` keeps beyond the rows of its last cycles, for a test.
    #[cfg(test)]
    Spare { key: String, rows: usize },
}

/// What the transcript tells its parent.
#[derive(Clone, Debug)]
pub enum Out {
    /// Keep the session ID of the thread in the repository (CLAUDE-5).
    KeepSession(String),
    /// A tool call ended: the agent may have changed files.
    Reload,
    /// The turn of a hold ended.
    Held(String),
    /// The turn ended. `follows`: a question of the agent waits; `next`: the next message of the
    /// queue, to send now.
    Ended {
        key: String,
        stop: String,
        follows: bool,
        next: Option<Outgoing>,
    },
    /// Send `out` to the agent now.
    Dispatch { key: String, out: Outgoing },
    /// Send a message to the turn that runs in the thread `key`, in this wire form; its answer
    /// comes back with `ticket` (INTER-1, INTER-7).
    Steer {
        key: String,
        ticket: String,
        priority: Priority,
        zendo: Option<ZendoMeta>,
        prompt: Vec<SteerText>,
    },
    /// The question that came to the thread `key` has the number `n` (RESP-1).
    Numbered { key: String, n: usize },
    /// The turn of the question `n` of the thread `key` ended; none: a turn without a number.
    Answered { key: String, n: Option<usize> },
    /// The questions `ns` of the thread `key` went back into the chat input: they do not run.
    Withdrawn { key: String, ns: Vec<usize> },
    /// Send the prompt `text` with `attach` to the agent in the thread `key`.
    Prompt {
        key: String,
        known: Option<String>,
        text: String,
        attach: Vec<Attachment>,
        reads: Vec<PathBuf>,
    },
    /// The Claude Code session of the thread answered: its turn ended.
    CliAnswered(String),
    /// The questions of the queue of `key`, to put back into the chat input.
    Queued { key: String, parts: Vec<String> },
    /// The first question of the tab `key` and its queue left the thread (ASIDE-18).
    Unsent { key: String, parts: Vec<String> },
    /// Ask the agent to open the session of the thread.
    Open(String),
    /// The answer to the question `request` of the agent; none: cancelled.
    Reply {
        request: u64,
        picks: Option<Vec<Pick>>,
    },
    /// The news came for a thread whose late turn the chat ended (HANDOFF-6). The group knows the
    /// thread from its event.
    Late,
    /// Open the file `place` of a step at its `line` (INTER-9).
    OpenStepFile { place: String, line: Option<u32> },
}

/// The transcript after the event at the time `at` of the message of the root (MSG-3): the laid
/// rows of a thread follow its items (MODEL-7).
pub fn update(threads: &mut Threads, msg: Msg, at: At) -> Vec<Out> {
    let out = match msg {
        Msg::Fit { .. } | Msg::Refit { .. } | Msg::Settle { .. } => threads.cycle(msg),
        #[cfg(test)]
        Msg::Budget { .. } | Msg::Spare { .. } => threads.cycle(msg),
        msg => event(threads, msg, at),
    };
    threads.follow();
    out
}

/// The transcript after an event of the agent or of the user, at the time `at`.
fn event(threads: &mut Threads, msg: Msg, at: At) -> Vec<Out> {
    let now = at.instant;
    match msg {
        Msg::News { key } => {
            if let Some(t) = threads.get_mut(&key).filter(|t| t.busy.is_some()) {
                t.news = Some(now);
            }
            if threads.get(&key).is_some_and(|t| t.dropped) {
                return vec![Out::Late];
            }
        }
        Msg::User { key, text } => {
            let t = threads.entry(&key);
            if t.busy.is_none() || matches!(t.items.last(), Some(Item::Info(_))) {
                t.push(Item::User(text), now);
            }
        }
        Msg::Text { key, text } => life::text(threads, &key, &text, now),
        Msg::Thought { key } => threads.entry(&key).thinking = true,
        Msg::Replay { key, user, text } => replay(threads, &key, user, text),
        Msg::Session { key, id, resumed } => {
            return session(threads, key, id, resumed).into_iter().collect();
        }
        Msg::Tool { key, tool } => {
            // A new tool call is a new step; an update of one is not (CLAUDE-81, C-10 of #132).
            let (kind, t) = (threads.steering, threads.entry(&key));
            if t.items.tool(&tool.id).is_none() {
                steer::stepped(t, kind, now);
            }
            return tools::tool_call(threads, &key, tool, now)
                .into_iter()
                .collect();
        }
        Msg::Item { key, item } => threads.entry(&key).push(item, now),
        Msg::TurnEnd { key, stop, held } => return life::turn_end(threads, key, stop, held, at),
        Msg::Ask { key, out, way } => return life::ask(threads, key, out, (way, now)),
        Msg::Send { key, out, known } => return send(threads, key, out, known, now),
        // The session of the fork is kept when it comes (CLAUDE-40).
        Msg::Hold { key, out } => drop(send(threads, key, out, None, now)),
        Msg::Said { key, text } => threads.entry(&key).said(text),
        Msg::Unsend { key, question } => return life::unsend(threads, key, question),
        Msg::Cli { key, message } => {
            return cli::cli_message(threads, key, message, now)
                .into_iter()
                .collect();
        }
        Msg::ToCli {
            key,
            sent,
            shown,
            info,
        } => cli::to_cli(threads, &key, sent, shown, info, now),
        Msg::Exited => return life::exited(threads),
        other => return life::life(threads, other, now),
    }
    vec![]
}

/// A question gets its number when it comes; 0 is no number yet (RESP-1).
fn numbered(threads: &mut Threads, out: Outgoing) -> Outgoing {
    let n = if out.n == 0 { threads.number() } else { out.n };
    Outgoing { n, ..out }
}

/// The question shows in the thread and its turn runs; the session of the thread is kept with
/// its first question (CLAUDE-40).
fn send(
    threads: &mut Threads,
    key: String,
    out: Outgoing,
    known: Option<String>,
    now: Instant,
) -> Vec<Out> {
    let out = numbered(threads, out);
    let t = threads.entry(&key);
    t.push(Item::User(out.question), now);
    t.said(out.text.clone());
    (t.busy, t.turn, t.news, t.dropped) = (Some(now), Some(out.n), Some(now), false);
    (t.outside, t.outside_at, t.stopping) = (None, None, None);
    t.asked = Some(t.items.last_change());
    t.primed |= !out.command;
    t.files.push(out.sent);
    let keep = t.session.is_some().then(|| Out::KeepSession(key.clone()));
    keep.into_iter()
        .chain([Out::Prompt {
            key,
            known,
            text: out.text,
            attach: out.attach,
            reads: out.reads,
        }])
        .collect()
}

/// A session without a question has no messages to resume: it is kept with its first one
/// (CLAUDE-40).
fn session(threads: &mut Threads, key: String, id: String, resumed: bool) -> Option<Out> {
    let t = threads.entry(&key);
    t.session = Some(id);
    if resumed {
        t.items
            .insert(0, Item::Info("resumed the earlier thread".into()));
    }
    t.busy.is_some().then_some(Out::KeepSession(key))
}

/// Earlier messages go before the question that is waiting now, if there is one.
fn replay(threads: &mut Threads, key: &str, user: bool, text: String) {
    let t = threads.entry(key);
    let waiting = t.busy.and_then(|_| t.items.last_user());
    let at = waiting.unwrap_or(t.items.len());
    let joins = |it: &Item| matches!((it, user), (Item::Agent(_), false) | (Item::User(_), true));
    if !at
        .checked_sub(1)
        .is_some_and(|i| t.items.append(i, joins, &text))
    {
        t.items.insert(
            at,
            if user {
                Item::User(text)
            } else {
                Item::Agent(text)
            },
        );
    }
}

mod ask;
mod cli;
mod life;
mod names;
pub(in crate::core::agent) mod rounds;
mod steer;
mod tools;
pub(in crate::core::agent::conversation) mod view_rounds;
pub use ask::Choice;

#[cfg(test)]
#[path = "transcript_tests.rs"]
mod tests;
