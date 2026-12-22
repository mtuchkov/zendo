//! The life of a thread of the transcript: it goes, starts again, opens, ends a late turn; its
//! queue; and the first question of a tab that leaves its thread.
use super::{Item, Msg, Out, Threads, ask};
use crate::core::shared::Items;
use std::iter;
use std::time::Instant;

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
            let parts: Vec<String> = threads
                .get_mut(&key)
                .map(|t| t.queue.drain(..).map(|o| o.question).collect())
                .unwrap_or_default();
            return (!parts.is_empty())
                .then_some(Out::Queued { key, parts })
                .into_iter()
                .collect();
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

/// The first question of a tab leaves its thread: the other items stay, the turn ends, and the
/// question goes back with the queue.
pub(super) fn unsend(threads: &mut Threads, key: String, question: String) -> Vec<Out> {
    let Some(mut t) = threads.remove(&key) else {
        return Vec::new();
    };
    let parts = iter::once(question.clone())
        .chain(t.queue.drain(..).map(|o| o.question))
        .collect();
    let kept: Vec<Item> = t
        .items
        .iter()
        .filter(|i| !matches!(i, Item::User(q) if *q == question))
        .cloned()
        .collect();
    let mut items = Items::new(threads.entry(&key).items.number());
    kept.into_iter().for_each(|i| items.push(i));
    (t.items, t.busy, t.turn, t.news) = (items, None, None, None);
    *threads.entry(&key) = t;
    vec![Out::Unsent { key, parts }]
}
