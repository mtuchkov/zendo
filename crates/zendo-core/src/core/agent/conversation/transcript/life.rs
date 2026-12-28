//! The life of a thread of the transcript: it goes, starts again, opens, ends a late turn; its
//! queue; and the first question of a tab that leaves its thread.
use super::steer::ANSWER_WITHIN;
use super::{At, Item, Msg, Out, Outgoing, Thread, Threads, ask, steer};
use crate::core::shared::Items;
use std::iter;
use std::rc::Rc;
use std::time::Instant;

/// The life of a thread at the time `now`: it goes, starts again, opens, ends a late turn; its
/// queue.
pub(super) fn life(threads: &mut Threads, msg: Msg, now: Instant) -> Vec<Out> {
    if steer_life::owns(&msg) {
        return steer_life::life(threads, msg, now);
    }
    match msg {
        Msg::Remove(key) => drop(threads.remove(&key)),
        Msg::Fresh { key, keep_queue } => {
            let queue = threads.remove(&key).map(|t| t.queue).unwrap_or_default();
            if keep_queue {
                threads.entry(&key).queue = queue;
            }
        }
        Msg::Next(key) => {
            let t = threads.entry(&key);
            return (!t.queue.is_empty())
                .then(|| Out::Dispatch {
                    out: t.queue.remove(0),
                    key,
                })
                .into_iter()
                .collect();
        }
        // What zendo holds goes into the input; the agent keeps its own (HANDOFF-11, S72-10).
        Msg::TakeQueue(key) => {
            let held = threads.get_mut(&key).map(steer::zendo_held);
            return put_back(&key, held.unwrap_or_default());
        }
        Msg::Open(key) => {
            let t = threads.entry(&key);
            let open = !t.opened && t.session.is_none();
            t.opened |= open;
            return open.then_some(Out::Open(key)).into_iter().collect();
        }
        Msg::Started { key, id, clear } => {
            let t = threads.entry(&key);
            t.session = Some(id);
            if clear {
                t.items.new_conversation();
            }
        }
        // A late turn is a stop: what the agent did not read goes back (CLAUDE-34, CLAUDE-75).
        Msg::Late { key } => return late(threads, &key, now),
        Msg::Undrop(key) => threads.entry(&key).dropped = false,
        Msg::Unsession(key) => {
            if let Some(t) = threads.get_mut(&key) {
                (t.session, t.opened) = (None, false);
            }
        }
        Msg::Share { from, to } => share(threads, &from, &to, now),
        Msg::Choose { key, choice } => {
            return ask::choose(threads, &key, choice).into_iter().collect();
        }
        Msg::Step { key, item, step } => ask::toggle_step(threads, &key, item, step),
        Msg::OpenStepFile { place, line } => return vec![Out::OpenStepFile { place, line }],
        Msg::Rename { old, new } => threads.rename(&old, new),
        _ => {}
    }
    vec![]
}

/// The thread `to` shows the history of the thread `from` as it is now before its own items, in a
/// new list of items: the tab lays its rows again. A new history takes the place of the one that
/// it showed: the tab shows what the agent forks (FORK-1, FORK-13, FORK-24).
fn share(threads: &mut Threads, from: &str, to: &str, now: Instant) {
    let history = threads
        .get(from)
        .map(|t| history(t, now))
        .unwrap_or_default();
    let mut t = threads.remove(to).unwrap_or_default();
    let own = (t.shared()..t.items.len()).filter_map(|i| t.items.shared(i));
    let own: Vec<Rc<Item>> = own.collect();
    let mut items = Items::new(threads.entry(to).items.number());
    let shared = history.len();
    history
        .into_iter()
        .chain(own)
        .for_each(|it| items.push_shared(it));
    t.items = items;
    t.set_shared(shared);
    *threads.entry(to) = t;
}

/// The history of `t` that a fork shows: the items of the turns that ended and the question of a
/// turn that runs, whose stamp `send` kept, shared; a question of the agent that waits for an
/// answer stays in `t` only (FORK-24).
fn history(t: &Thread, now: Instant) -> Vec<Rc<Item>> {
    let asked = t.busy.and(t.turn).and(t.asked);
    let question = asked.and_then(|s| (0..t.items.len()).rev().find(|i| t.items.stamp(*i) == s));
    // An answer that came with no turn and runs, with an event within its time, goes not at all;
    // one that has ended goes like any other history (CLAUDE-77, B-4 and C-9 of #132).
    let runs = t
        .outside_at
        .is_some_and(|at| now.saturating_duration_since(at) < ANSWER_WITHIN);
    let end = question
        .map(|at| at + 1)
        .or(t.outside.filter(|_| runs))
        .unwrap_or(t.items.len());
    (0..end)
        .filter(|i| !ask::waits(&t.items[*i]))
        .filter_map(|i| t.items.shared(i))
        .collect()
}

/// The first question of a tab leaves its thread: the other items stay, the turn ends, and the
/// question goes back with the queue.
pub(super) fn unsend(threads: &mut Threads, key: String, question: String) -> Vec<Out> {
    let Some(mut t) = threads.remove(&key) else {
        return Vec::new();
    };
    let ns = t
        .turn
        .into_iter()
        .chain(t.queue.iter().map(|o| o.n))
        .collect();
    let parts = iter::once(question.clone())
        .chain(t.queue.drain(..).map(|o| o.question))
        .collect();
    // Only the question that the tab sent goes, never an item of the shared history; the rest
    // stays shared (FORK-24).
    let mut kept: Vec<Rc<Item>> = (0..t.items.len())
        .filter_map(|i| t.items.shared(i))
        .collect();
    let shared = t.shared().min(kept.len());
    if let Some(at) = kept[shared..]
        .iter()
        .rposition(|i| matches!(&**i, Item::User(q) if *q == question))
    {
        kept.remove(shared + at);
    }
    let mut items = Items::new(threads.entry(&key).items.number());
    kept.into_iter().for_each(|i| items.push_shared(i));
    (t.items, t.busy, t.turn, t.news) = (items, None, None, None);
    *threads.entry(&key) = t;
    let withdrawn = Out::Withdrawn {
        key: key.clone(),
        ns,
    };
    vec![withdrawn, Out::Unsent { key, parts }]
}

/// The turn ends: the runs of tools get their time, a stop says so; a held turn ends its hold,
/// else the next message of the queue goes.
pub(super) fn turn_end(
    threads: &mut Threads,
    key: String,
    stop: String,
    held: bool,
    now: At,
) -> Vec<Out> {
    let t = threads.entry(&key);
    (t.busy, t.thinking) = (None, false);
    let running = |it: &Item| matches!(it, Item::Tools { took: None, .. });
    for i in t.items.open_tools() {
        t.items.change(i, running, |it| {
            if let Item::Tools { took, started, .. } = it {
                *took = Some(now.since(*started))
            }
        });
    }
    if stop == "cancelled" {
        t.push(Item::Info("stopped".into()), now.instant);
    }
    ask::close_in_turn(t);
    (t.outside, t.outside_at) = (None, None);
    let report = t.report.take();
    // A stop, or a turn that failed, puts back what the agent did not read (CLAUDE-34,
    // CLAUDE-75, HANDOFF-11); else the agent keeps what it got, and a dropped message waits in
    // zendo (CLAUDE-82).
    let stopped = t.stopping.take().is_some() || stop == "cancelled" || stop == "error";
    let back = stopped.then(|| steer::not_read(t, report.clone()));
    if back.is_none() {
        steer::ended(t, report.clone());
        // The report holds for a request that has no answer yet (C-4 of #132).
        t.report = steer::sending(t).then_some(report).flatten();
    }
    let mut outs = vec![Out::Answered {
        key: key.clone(),
        n: t.turn,
    }];
    outs.extend(back.map(|b| put_back(&key, b)).unwrap_or_default());
    if held {
        steer::resolve_sending(t);
        outs.push(Out::Held(key));
        return outs;
    }
    // `/new` alone sends nothing: the end of the answer rings as with an empty queue (ATTN-5).
    let follows = t.question_waits();
    let next = steer::next_question(t);
    outs.push(Out::Ended {
        key,
        stop,
        follows,
        next,
    });
    outs
}

/// A stopped turn of the thread `key` that did not end in its time ends now; its late messages do
/// not show, and what the agent did not read goes back (CLAUDE-34, CLAUDE-75, HANDOFF-6).
pub(super) fn late(threads: &mut Threads, key: &str, now: Instant) -> Vec<Out> {
    let t = threads.entry(key);
    (t.busy, t.thinking, t.dropped, t.stopping) = (None, false, true, None);
    t.push(Item::Info("stopped".into()), now);
    let report = t.report.take();
    put_back(key, steer::not_read(t, report))
}

/// The messages `back` of the thread `key` go back into the chat input, in their order: they do
/// not run (CLAUDE-34).
pub(super) fn put_back(key: &str, back: Vec<Outgoing>) -> Vec<Out> {
    if back.is_empty() {
        return Vec::new();
    }
    let ns = back.iter().map(|o| o.n).collect();
    let parts = back.into_iter().map(|o| o.question).collect();
    let key = key.to_string();
    let withdrawn = Out::Withdrawn {
        key: key.clone(),
        ns,
    };
    vec![withdrawn, Out::Queued { key, parts }]
}

#[path = "steer_life.rs"]
mod steer_life;
pub(super) use steer_life::{ask, exited, text};
