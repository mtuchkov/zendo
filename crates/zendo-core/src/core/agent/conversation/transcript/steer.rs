//! The messages that the user sends while a turn runs (docs/zendo/chat-during-an-answer.md): the
//! queue of `chat.send_now` waits for the end of the turn; a message of `chat.send` goes to an
//! agent that can steer, else it waits in zendo; `chat.steer_now` gives the agent all that waits
//! at once; a stop puts back what the agent did not read. The thread decides each of these with
//! its data (ADR 0048, rule 2); the agent group tells it what the agent can do (`Steering`).
use super::{Item, Out, Outgoing, Thread};
use crate::core::shared::agent::{
    Attachment, Priority, SteerOutcome, SteerText, Steering, Way, ZendoMeta, wire_id,
};
use std::iter;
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
    let (mut sequence, mut joined) = (Vec::new(), String::new());
    for s in t.steers.iter_mut().filter(waiting) {
        let agent = !matches!(s.at, Held::Zendo);
        sequence.push((wire_id(s.out.n), (!agent).then(|| text_of(&s.out))));
        joined.push_str(&as_written(&s.out));
        s.at = sent_at(ticket, now, agent, true);
    }
    // The adapter writes the sequence as one user message, its texts joined (FORK-25).
    t.said(joined);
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

/// The adapter of zendo handed the messages `ids` to the agent (INTER-6): proof that the agent got
/// each, also one that zendo took back for a slow answer (CLAUDE-74, C-5 of #132).
pub(super) fn handed_over(t: &mut Thread, ids: &[String], now: Instant) {
    let (mut read, mut said) = (Vec::new(), Vec::new());
    for s in &mut t.steers {
        if s.at != Held::Read && ids.contains(&wire_id(s.out.n)) {
            s.at = Held::Read;
            read.push(s.out.question.clone());
            said.push(s.out.text.clone());
        }
    }
    // The agent has the messages now: a copy of its session may end with one (FORK-25).
    said.into_iter().for_each(|text| t.said(text));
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

/// The text of a message as the adapter of zendo writes it into the agent session: its text, then
/// the link of each file, `[@name](file://path)`; an image goes as an image (FORK-25).
fn as_written(out: &Outgoing) -> String {
    let links = out.attach.iter().filter_map(|a| match a {
        Attachment::File(p) => {
            let name = p.file_name().map(|n| n.to_string_lossy().into_owned());
            Some(format!(
                "[@{}](file://{})",
                name.unwrap_or_default(),
                p.display()
            ))
        }
        Attachment::Image(_) => None,
    });
    iter::once(out.text.clone()).chain(links).collect()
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

#[path = "steer_end.rs"]
mod end;
use end::{after_end, settle_after_end};
pub(super) use end::{
    due_at, ended, give_back, next_question, not_read, overdue, resolve_sending, sending,
    stop_due_at, take_back, zendo_held,
};

#[cfg(test)]
#[path = "steer_tests.rs"]
mod tests;
