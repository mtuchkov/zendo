//! The life of a thread of the transcript: it goes, starts again, opens, ends a late turn; its
//! queue; and the first question of a tab that leaves its thread.
use super::{Item, Msg, Out, Outgoing, Thread, Threads, ask};
use crate::core::shared::Items;
use std::time::Instant;
use std::{iter, mem};

/// The life of a thread at the time `now`: it goes, starts again, opens, ends a late turn; its
/// queue.
pub(super) fn life(threads: &mut Threads, msg: Msg, now: Instant) -> Vec<Out> {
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
        Msg::TakeQueue(key) => {
            let queue: Vec<_> = threads
                .get_mut(&key)
                .map(|t| mem::take(&mut t.queue))
                .unwrap_or_default();
            if queue.is_empty() {
                return Vec::new();
            }
            let ns = queue.iter().map(|o| o.n).collect();
            let parts = queue.into_iter().map(|o| o.question).collect();
            let withdrawn = Out::Withdrawn {
                key: key.clone(),
                ns,
            };
            return vec![withdrawn, Out::Queued { key, parts }];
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
        Msg::Late { key } => {
            let t = threads.entry(&key);
            (t.busy, t.thinking, t.dropped) = (None, false, true);
            t.push(Item::Info("stopped".into()), now);
        }
        Msg::Undrop(key) => threads.entry(&key).dropped = false,
        Msg::Unsession(key) => {
            if let Some(t) = threads.get_mut(&key) {
                (t.session, t.opened) = (None, false);
            }
        }
        Msg::Copy { from, to } => copy(threads, &from, &to),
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

/// The items of `from` go before the items of `to`, in their order, in the place of an earlier
/// copy; a question of the agent that waits for an answer stays in `from` only (FORK-1). While a
/// turn of `from` runs, the copy ends before its question: the copy has no half turn (FORK-13).
fn copy(threads: &mut Threads, from: &str, to: &str) {
    let items: Vec<Item> = threads.get(from).map(ended_turns).unwrap_or_default();
    let (copied, earlier) = (items.len(), threads.get(to).map_or(0, Thread::copied));
    if earlier == 0 {
        let t = threads.entry(to);
        items.into_iter().rev().for_each(|i| t.items.insert(0, i));
    } else if let Some(mut t) = threads.remove(to) {
        // A fork that failed kept its copy: the list starts again, with the new copy.
        let rest: Vec<Item> = t.items.iter().skip(earlier).cloned().collect();
        t.items = Items::new(threads.entry(to).items.number());
        items.into_iter().chain(rest).for_each(|i| t.items.push(i));
        *threads.entry(to) = t;
    }
    threads.entry(to).set_copied(copied);
}

/// The items of the turns of `t` that ended, without a question of the agent that waits: a turn
/// that runs starts at the question of the user that `send` gave it last.
fn ended_turns(t: &Thread) -> Vec<Item> {
    let runs = t.busy.is_some() && t.turn.is_some();
    let started = runs
        .then(|| t.items.iter().rposition(|i| matches!(i, Item::User(_))))
        .flatten();
    let end = started.unwrap_or(t.items.len());
    t.items
        .iter()
        .take(end)
        .filter(|i| !ask::waits(i))
        .cloned()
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
    // Only the question that the tab sent goes, never an item of the copy of the thread.
    let mut kept: Vec<Item> = t.items.iter().cloned().collect();
    let copied = t.copied().min(kept.len());
    if let Some(at) = kept[copied..]
        .iter()
        .rposition(|i| matches!(i, Item::User(q) if *q == question))
    {
        kept.remove(copied + at);
    }
    let mut items = Items::new(threads.entry(&key).items.number());
    kept.into_iter().for_each(|i| items.push(i));
    (t.items, t.busy, t.turn, t.news) = (items, None, None, None);
    *threads.entry(&key) = t;
    let withdrawn = Out::Withdrawn {
        key: key.clone(),
        ns,
    };
    vec![withdrawn, Out::Unsent { key, parts }]
}

/// The question `out` comes to the thread `key` and gets its number: it waits in the queue while
/// a turn runs (CLAUDE-66), else it goes now.
pub(super) fn ask(threads: &mut Threads, key: String, out: Outgoing) -> Vec<Out> {
    let out = super::numbered(threads, out);
    let came = Out::Numbered {
        key: key.clone(),
        n: out.n,
    };
    match threads.get_mut(&key).filter(|t| t.busy.is_some()) {
        Some(t) => {
            t.queue.push(out);
            vec![came]
        }
        None => vec![came, Out::Dispatch { key, out }],
    }
}
