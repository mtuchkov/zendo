//! The life of a thread of the transcript: it goes, starts again, opens, ends a late turn; its
//! queue; a question that goes, with the notes for the agent; and the first question of a tab that
//! leaves its thread.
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
        Msg::Note { key, text } => threads.entry(&key).note(text),
        Msg::Noted { key, out } => return given(threads, key, out),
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
/// copy; a question of the agent that waits for an answer stays in `from` only (FORK-1).
fn copy(threads: &mut Threads, from: &str, to: &str) {
    let items: Vec<Item> = threads
        .get(from)
        .map(|t| t.items.iter().filter(|i| !ask::waits(i)).cloned().collect())
        .unwrap_or_default();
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
    let out = numbered(threads, out);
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

/// A question gets its number when it comes; 0 is no number yet (RESP-1).
fn numbered(threads: &mut Threads, out: Outgoing) -> Outgoing {
    let n = if out.n == 0 { threads.number() } else { out.n };
    Outgoing { n, ..out }
}

/// The question shows in the thread and its turn runs; the session of the thread is kept with
/// its first question (CLAUDE-40).
pub(super) fn send(
    threads: &mut Threads,
    key: String,
    out: Outgoing,
    known: Option<String>,
    now: Instant,
) -> Vec<Out> {
    let out = numbered(threads, out);
    let t = threads.entry(&key);
    t.push(Item::User(out.question), now);
    (t.busy, t.turn, t.news, t.dropped) = (Some(now), Some(out.n), Some(now), false);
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

/// The notes for the agent that wait in the thread `key` go before the text of `out`, a question
/// whose prompt goes now (BG-15).
pub(super) fn noted(threads: &mut Threads, key: &str, out: Outgoing) -> Outgoing {
    let text = threads.entry(key).with_notes(out.text, out.command);
    Outgoing { text, ..out }
}

/// `out` goes to the agent outside the transcript: it takes the notes of the thread `key`, which
/// the parent reads (BG-15, ASIDE-3).
fn given(threads: &mut Threads, key: String, out: Outgoing) -> Vec<Out> {
    let out = noted(threads, &key, out);
    vec![Out::Noted(out)]
}
