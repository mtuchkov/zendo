//! The life of a thread of the transcript: it goes, starts again, opens, ends a late turn; its
//! queue; and the first question of a tab that leaves its thread.
use super::{Item, Msg, Out, Outgoing, Thread, Threads, ask};
use crate::core::shared::Items;
use std::rc::Rc;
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
        Msg::Share { from, to } => share(threads, &from, &to),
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

/// The thread `to` shows the history of the thread `from` before its own items, once, in a new
/// list of items: the tab lays its rows again (FORK-1, FORK-13, FORK-24).
fn share(threads: &mut Threads, from: &str, to: &str) {
    if threads.get(to).is_some_and(|t| t.shared() > 0) {
        return;
    }
    let history = threads.get(from).map(history).unwrap_or_default();
    if history.is_empty() {
        return;
    }
    let mut t = threads.remove(to).unwrap_or_default();
    let own: Vec<Rc<Item>> = (0..t.items.len())
        .filter_map(|i| t.items.shared(i))
        .collect();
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
fn history(t: &Thread) -> Vec<Rc<Item>> {
    let asked = t.busy.and(t.turn).and(t.asked);
    let question = asked.and_then(|s| (0..t.items.len()).rev().find(|i| t.items.stamp(*i) == s));
    let end = question.map_or(t.items.len(), |at| at + 1);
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
