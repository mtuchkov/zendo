//! The life of a thread of the transcript: it goes, starts again, opens, ends a late turn; its
//! queue; and the first question of a tab that leaves its thread.
use super::*;

/// The life of a thread: it goes, starts again, opens, ends a late turn; its queue.
pub(super) fn life(threads: &mut Threads, msg: Msg) -> Vec<Out> {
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
            return (!t.queue.is_empty()).then(|| Out::Dispatch { out: t.queue.remove(0), key }).into_iter().collect();
        }
        Msg::TakeQueue(key) => {
            let parts: Vec<String> = threads.get_mut(&key).map(|t| t.queue.drain(..).map(|o| o.question).collect()).unwrap_or_default();
            return (!parts.is_empty()).then_some(Out::Queued { key, parts }).into_iter().collect();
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
        Msg::Late { key, now } => {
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
        Msg::Choose { key, choice } => return ask::choose(threads, &key, choice).into_iter().collect(),
        Msg::Step { key, item, step } => ask::toggle_step(threads, &key, item, step),
        Msg::Rename { old, new } => threads.rename(&old, new),
        _ => {}
    }
    vec![]
}

/// The items of `from` go before the items of `to`, in their order; a question of the agent that
/// waits for an answer stays in `from` only (FORK-1).
fn copy(threads: &mut Threads, from: &str, to: &str) {
    let open = |i: &Item| matches!(i, Item::Question(a) if !a.done);
    let items: Vec<Item> = threads.get(from).map(|t| t.items.iter().filter(|i| !open(i)).cloned().collect()).unwrap_or_default();
    let t = threads.entry(to);
    items.into_iter().rev().for_each(|i| t.items.insert(0, i));
}

/// The first question of a tab leaves its thread: the other items stay, the turn ends, and the
/// question goes back with the queue.
pub(super) fn unsend(threads: &mut Threads, key: String, question: String) -> Vec<Out> {
    let Some(mut t) = threads.remove(&key) else { return Vec::new() };
    let parts = std::iter::once(question.clone()).chain(t.queue.drain(..).map(|o| o.question)).collect();
    let kept: Vec<Item> = t.items.iter().filter(|i| !matches!(i, Item::User(q) if *q == question)).cloned().collect();
    let mut items = crate::core::shared::Items::new(threads.entry(&key).items.number());
    kept.into_iter().for_each(|i| items.push(i));
    (t.items, t.busy, t.turn, t.news) = (items, None, None, None);
    *threads.entry(&key) = t;
    vec![Out::Unsent { key, parts }]
}

