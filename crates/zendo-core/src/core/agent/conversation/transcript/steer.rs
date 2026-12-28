//! The messages that the user sends while a turn runs (docs/zendo/chat-during-an-answer.md): the
//! queue of `chat.send_now` waits for the end of the turn; a message of `chat.send` goes to an
//! agent that can steer, else it waits in zendo; `chat.steer_now` gives the agent all that waits
//! at once; a stop puts back what the agent did not read. The thread decides each of these with
//! its data (ADR 0048, rule 2); the agent group tells it what the agent can do (`Steering`).
use super::{Item, Out, Outgoing, Thread};
use crate::core::shared::agent::{
    Priority, SteerOutcome, SteerText, Steering, Way, ZendoMeta, wire_id,
};
use std::mem;
use std::time::{Duration, Instant};

/// The time that the agent has to answer a steering request; after it, zendo holds the message
/// again (FAIL-1), as a stop has this time to end (HANDOFF-6).
pub const ANSWER_WITHIN: Duration = Duration::from_secs(5);

/// Where a message of `chat.send` or `chat.steer_now` is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    /// zendo holds it: the agent cannot steer, or did not take it (INTER-8, CLAUDE-82).
    Zendo,
    /// Its request with the number `ticket` went at `since` and has no answer yet; `agent`: the
    /// agent held it before; `now`: a request of `chat.steer_now`.
    Sending {
        ticket: usize,
        since: Instant,
        agent: bool,
        now: bool,
    },
    /// The agent holds it and did not read it yet (`↪ next step`, INTER-6).
    Agent,
    /// The agent got it (`↪`, INTER-6).
    Read,
}

/// A message of `chat.send` or `chat.steer_now` during a turn, and where it is.
#[derive(Clone, Debug)]
pub struct Steer {
    pub out: Outgoing,
    pub at: Held,
}

/// The question `out` comes while a turn of `t` runs, sent the way `way` (INTER-1, INTER-8,
/// CLAUDE-66). `/new`, and each message behind a `/new` that waits, waits in the queue for the
/// new thread (HISTORY-10).
pub(super) fn busy_ask(
    t: &mut Thread,
    key: &str,
    out: Outgoing,
    (way, kind, now): (Way, Steering, Instant),
) -> Vec<Out> {
    if way == Way::Later || out.fresh || t.queue.iter().any(|o| o.fresh) {
        t.queue.push(out);
        return Vec::new();
    }
    if way == Way::SteerNow {
        return steer_now(t, key, Some(out), (kind, now));
    }
    if !kind.steers() {
        t.steers.push(Steer {
            out,
            at: Held::Zendo,
        });
        return Vec::new();
    }
    let ticket = out.n;
    let zendo = (kind == Steering::Hold).then(|| ZendoMeta::Id(wire_id(ticket)));
    let prompt = vec![text_of(&out)];
    t.steers.push(Steer {
        out,
        at: sent_at(ticket, now, false, false),
    });
    vec![steer_out(
        key,
        wire_id(ticket),
        Priority::Next,
        zendo,
        prompt,
    )]
}

/// `chat.steer_now` in the thread `t` while its turn runs: the agent gets at once each message
/// that waits, in the order sent, and then `new` (INTER-7, CLAUDE-74, CLAUDE-80). An agent that
/// cannot steer keeps `new` as INTER-8 keeps a message, and the thread says why (CLAUDE-78).
pub(super) fn steer_now(
    t: &mut Thread,
    key: &str,
    new: Option<Outgoing>,
    (kind, now): (Steering, Instant),
) -> Vec<Out> {
    if !kind.steers() {
        return cannot_steer(t, new, kind, now);
    }
    let before_new = t
        .queue
        .iter()
        .position(|o| o.fresh)
        .unwrap_or(t.queue.len());
    let waiting = t.queue.drain(..before_new).chain(new).map(|out| Steer {
        out,
        at: Held::Zendo,
    });
    t.steers.extend(waiting);
    t.steers.sort_by_key(|s| s.out.n);
    match kind {
        Steering::NextStep => next_step_now(t, key, now),
        _ => hold_now(t, key, now),
    }
}

/// `chat.steer_now` for an agent that cannot steer: what waits stays where it is, and the thread
/// says why (CLAUDE-78, CLAUDE-14); a message that came with it waits as INTER-8 says.
fn cannot_steer(t: &mut Thread, new: Option<Outgoing>, kind: Steering, now: Instant) -> Vec<Out> {
    let why = match kind {
        Steering::NoAdapter => {
            "the urgent send needs the adapter of zendo: messages wait for the end of the turn"
        }
        _ => "this agent takes no message during a turn: messages wait for the end of the turn",
    };
    let held = new.map(|out| Steer {
        out,
        at: Held::Zendo,
    });
    t.steers.extend(held);
    t.push(Item::Info(why.into()), now);
    Vec::new()
}

/// The adapter of zendo gets the ids of the messages that it holds and the texts of the messages
/// that zendo holds, in the order sent, as one message (ADR 0055).
fn hold_now(t: &mut Thread, key: &str, now: Instant) -> Vec<Out> {
    let waiting = |s: &&mut Steer| s.at != Held::Read;
    if !t.steers.iter().any(|s| s.at != Held::Read) {
        return Vec::new();
    }
    let ticket = next_urgent(t);
    let mut sequence = Vec::new();
    for s in t.steers.iter_mut().filter(waiting) {
        let agent = !matches!(s.at, Held::Zendo);
        sequence.push((wire_id(s.out.n), (!agent).then(|| text_of(&s.out))));
        s.at = sent_at(ticket, now, agent, true);
    }
    let zendo = Some(ZendoMeta::Sequence(sequence));
    vec![steer_out(
        key,
        urgent_id(ticket),
        Priority::Now,
        zendo,
        Vec::new(),
    )]
}

/// Codex holds the messages of `chat.send` already: it gets the messages that zendo holds and the
/// new text, in the order sent, as one message (CLAUDE-80).
fn next_step_now(t: &mut Thread, key: &str, now: Instant) -> Vec<Out> {
    let held = |s: &&mut Steer| s.at == Held::Zendo;
    if !t.steers.iter().any(|s| s.at == Held::Zendo) {
        return Vec::new();
    }
    let ticket = next_urgent(t);
    let mut prompt = Vec::new();
    for s in t.steers.iter_mut().filter(held) {
        prompt.push(text_of(&s.out));
        s.at = sent_at(ticket, now, false, true);
    }
    vec![steer_out(
        key,
        urgent_id(ticket),
        Priority::Now,
        None,
        prompt,
    )]
}

/// The answer `outcome` of the agent to the request `ticket`; an answer that no message waits for
/// changes nothing (TICKET-1). A request that no turn took goes as the next question; a request
/// that the agent refused waits in zendo (CLAUDE-82). True when a message waited for it.
pub(super) fn steered(
    t: &mut Thread,
    ticket: &str,
    outcome: SteerOutcome,
    (kind, now): (Steering, Instant),
) -> bool {
    let (mut read, mut found) = (Vec::new(), false);
    let (ended, dropped) = (t.busy.is_none(), t.report.clone().unwrap_or_default());
    for s in &mut t.steers {
        let Held::Sending {
            ticket: n,
            agent,
            now: urgent,
            ..
        } = s.at
        else {
            continue;
        };
        if ticket_id(n, urgent) != ticket {
            continue;
        }
        found = true;
        if ended {
            s.at = after_end(outcome, agent, dropped.contains(&wire_id(s.out.n)));
            continue;
        }
        s.at = match outcome {
            SteerOutcome::Held | SteerOutcome::Injected if kind == Steering::Hold && urgent => {
                Held::Read
            }
            SteerOutcome::Held | SteerOutcome::Injected => Held::Agent,
            SteerOutcome::Failed if agent => Held::Agent,
            SteerOutcome::Failed | SteerOutcome::PromptRequired => Held::Zendo,
        };
        if s.at == Held::Read {
            read.push(s.out.question.clone());
        }
    }
    read.into_iter().for_each(|q| show_read(t, q, now));
    settle_after_end(t);
    found
}

/// Where a message is whose request got the answer `outcome` after the end of its turn: the end
/// handed over each message that the agent held or took (`Read`, which leaves the thread), unless
/// the drop report names it; a message that no turn took waits in zendo (C-4 of #132).
fn after_end(outcome: SteerOutcome, agent: bool, dropped: bool) -> Held {
    match outcome {
        _ if dropped => Held::Zendo,
        SteerOutcome::Held | SteerOutcome::Injected => Held::Read,
        SteerOutcome::Failed if agent => Held::Read,
        SteerOutcome::Failed | SteerOutcome::PromptRequired => Held::Zendo,
    }
}

/// After the end of the turn, the messages that the agent got leave the thread, and the drop
/// report goes once no request waits for its answer.
fn settle_after_end(t: &mut Thread) {
    if t.busy.is_some() {
        return;
    }
    t.steers.retain(|s| s.at != Held::Read);
    if !sending(t) {
        t.report = None;
    }
}

/// The turn of `t` ended in the waiting view: zendo holds each message whose request has no
/// answer, so it goes into the input, and a late answer finds none (HANDOFF-11, C-1 of #132).
pub(super) fn resolve_sending(t: &mut Thread) {
    for s in &mut t.steers {
        if matches!(s.at, Held::Sending { .. }) {
            s.at = Held::Zendo;
        }
    }
    t.report = None;
}

/// The adapter of zendo handed the messages `ids` to the agent (INTER-6): proof that the agent got
/// each, also one that zendo took back for a slow answer (CLAUDE-74, C-5 of #132).
pub(super) fn handed_over(t: &mut Thread, ids: &[String], now: Instant) {
    let mut read = Vec::new();
    for s in &mut t.steers {
        if s.at != Held::Read && ids.contains(&wire_id(s.out.n)) {
            s.at = Held::Read;
            read.push(s.out.question.clone());
        }
    }
    read.into_iter().for_each(|q| show_read(t, q, now));
}

/// Codex showed a new text or a new step: it read each message that it held (CLAUDE-81).
pub(super) fn stepped(t: &mut Thread, kind: Steering, now: Instant) {
    if kind != Steering::NextStep || t.busy.is_none() {
        return;
    }
    handed_over(t, &agent_held(t), now);
}

/// The ids of the messages that the agent holds and did not read.
fn agent_held(t: &Thread) -> Vec<String> {
    t.steers
        .iter()
        .filter(|s| s.at == Held::Agent)
        .map(|s| wire_id(s.out.n))
        .collect()
}

/// A message that the agent got shows at the place where it went, with `↪` (INTER-6).
fn show_read(t: &mut Thread, question: String, now: Instant) {
    t.push(Item::Steered(question), now);
}

/// A request that got no answer within `ANSWER_WITHIN` at `now`: zendo holds its messages again,
/// and a late answer finds none (FAIL-1, TICKET-1).
pub(super) fn overdue(t: &mut Thread, now: Instant) {
    let (ended, dropped) = (t.busy.is_none(), t.report.clone().unwrap_or_default());
    for s in &mut t.steers {
        if let Held::Sending { since, agent, .. } = s.at
            && now.saturating_duration_since(since) >= ANSWER_WITHIN
        {
            s.at = match ended {
                true => after_end(
                    SteerOutcome::Failed,
                    agent,
                    dropped.contains(&wire_id(s.out.n)),
                ),
                false if agent => Held::Agent,
                false => Held::Zendo,
            };
        }
    }
    settle_after_end(t);
}

/// The time at which the oldest request of `t` that has no answer is overdue.
pub(super) fn due_at(t: &Thread) -> Option<Instant> {
    t.steers
        .iter()
        .filter_map(|s| match s.at {
            Held::Sending { since, .. } => Some(since + ANSWER_WITHIN),
            _ => None,
        })
        .min()
}

/// The time at which a stop of the turn of `t` that did not end is over (HANDOFF-6, C-3 of #132).
pub(super) fn stop_due_at(t: &Thread) -> Option<Instant> {
    t.busy.and(t.stopping).map(|since| since + ANSWER_WITHIN)
}

/// A request of the thread has no answer yet: the next question waits for it (A-2 of #132).
pub(super) fn sending(t: &Thread) -> bool {
    t.steers
        .iter()
        .any(|s| matches!(s.at, Held::Sending { .. }))
}

/// The turn of `t` ended by itself, with the drop report `dropped` of the adapter: a message that
/// the agent got or holds is the agent's; a dropped one waits in zendo (CLAUDE-82).
pub(super) fn ended(t: &mut Thread, dropped: Option<Vec<String>>) {
    let dropped = dropped.unwrap_or_default();
    t.steers.retain_mut(|s| match s.at {
        Held::Read => false,
        Held::Agent if dropped.contains(&wire_id(s.out.n)) => {
            s.at = Held::Zendo;
            true
        }
        Held::Agent => false,
        Held::Zendo | Held::Sending { .. } => true,
    });
}

/// The question that goes when the turn of `t` ended: a message of `chat.send` that zendo holds
/// first, then the queue of `chat.send_now` (INTER-13, CLAUDE-66). None while a request has no
/// answer yet.
pub(super) fn next_question(t: &mut Thread) -> Option<Outgoing> {
    if sending(t) {
        return None;
    }
    match t.steers.iter().position(|s| s.at == Held::Zendo) {
        Some(i) => Some(t.steers.remove(i).out),
        None => (!t.queue.is_empty()).then(|| t.queue.remove(0)),
    }
}

/// A stop of the turn of `t`, or its late end, or the end of the agent: each message that the
/// agent did not read leaves the thread, in the order sent: the queue, the messages that zendo
/// holds, and of the messages that the agent held, the ones that the adapter reports as dropped,
/// or with no report, all of them (CLAUDE-34, CLAUDE-75, CLAUDE-81).
pub(super) fn not_read(t: &mut Thread, dropped: Option<Vec<String>>) -> Vec<Outgoing> {
    let back = |s: &Steer| match s.at {
        Held::Read => false,
        Held::Agent => dropped
            .as_ref()
            .is_none_or(|d| d.contains(&wire_id(s.out.n))),
        Held::Zendo | Held::Sending { .. } => true,
    };
    let steers = mem::take(&mut t.steers).into_iter();
    let mut outs: Vec<Outgoing> = steers.filter(|s| back(s)).map(|s| s.out).collect();
    outs.append(&mut t.queue);
    outs.sort_by_key(|o| o.n);
    outs
}

/// The messages that zendo holds leave the thread, in the order sent; the agent keeps its own
/// (HANDOFF-11, S72-10).
pub(super) fn zendo_held(t: &mut Thread) -> Vec<Outgoing> {
    let (zendo, rest): (Vec<Steer>, Vec<Steer>) = mem::take(&mut t.steers)
        .into_iter()
        .partition(|s| s.at == Held::Zendo);
    t.steers = rest;
    let mut outs: Vec<Outgoing> = zendo.into_iter().map(|s| s.out).collect();
    outs.append(&mut t.queue);
    outs.sort_by_key(|o| o.n);
    outs
}

/// The user brought the message `text` back into the input with `up`: it leaves the thread where
/// zendo holds it; the agent keeps a message that it holds, and the thread says so (INTER-14).
pub(super) fn take_back(t: &mut Thread, text: &str, now: Instant) -> Option<usize> {
    if let Some(i) = t.queue.iter().rposition(|o| o.question == text) {
        let out = t.queue.remove(i);
        t.taken.push((out.clone(), true));
        return Some(out.n);
    }
    let i = t.steers.iter().rposition(|s| s.out.question == text)?;
    if t.steers[i].at == Held::Zendo {
        let out = t.steers.remove(i).out;
        t.taken.push((out.clone(), false));
        return Some(out.n);
    }
    let went = "this message already went to the agent: it stays with the agent";
    t.push(Item::Info(went.into()), now);
    None
}

/// The browse of the history left the message `text`, which `up` took back: it waits again at its
/// place, in the order sent (INTER-14, C-6 of #132).
pub(super) fn give_back(t: &mut Thread, text: &str) {
    let Some(i) = t.taken.iter().rposition(|(o, _)| o.question == text) else {
        return;
    };
    let (out, queued) = t.taken.remove(i);
    if queued {
        let at = t.queue.partition_point(|o| o.n < out.n);
        return t.queue.insert(at, out);
    }
    t.steers.push(Steer {
        out,
        at: Held::Zendo,
    });
    t.steers.sort_by_key(|s| s.out.n);
}

/// The text of a message with its attachments, as one part of a steering request.
fn text_of(out: &Outgoing) -> SteerText {
    SteerText {
        text: out.text.clone(),
        attach: out.attach.clone(),
    }
}

fn sent_at(ticket: usize, since: Instant, agent: bool, now: bool) -> Held {
    Held::Sending {
        ticket,
        since,
        agent,
        now,
    }
}

/// A new ticket for a request of `chat.steer_now`: its own, apart from the ids of the messages
/// (TICKET-1, C-7 of #132).
fn next_urgent(t: &mut Thread) -> usize {
    t.urgent += 1;
    t.urgent
}

/// The ticket of a request of `chat.steer_now` on the wire.
fn urgent_id(k: usize) -> String {
    format!("s{k}")
}

/// The ticket of the request `n` on the wire: the id of its message, or of a `chat.steer_now`.
fn ticket_id(n: usize, urgent: bool) -> String {
    if urgent { urgent_id(n) } else { wire_id(n) }
}

fn steer_out(
    key: &str,
    ticket: String,
    priority: Priority,
    zendo: Option<ZendoMeta>,
    prompt: Vec<SteerText>,
) -> Out {
    Out::Steer {
        key: key.to_string(),
        ticket,
        priority,
        zendo,
        prompt,
    }
}

#[cfg(test)]
#[path = "steer_tests.rs"]
mod tests;
