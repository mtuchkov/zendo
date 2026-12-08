//! The rows after the items of a thread with no theme (MODEL-7): the status of the turn, the queue,
//! the state of the Claude Code session and of the link to the agent, and what the chat says with
//! no item. What changes with the time or the keymap has a place in its row, which the draw fills
//! (VIEW-8, KEYMAP-11); a row with a place is not wrapped, so no count depends on the clock.
use super::question_of;
use crate::core::transcript::Thread;
use crate::core::shared::{Item, ToolUse};
use crate::text::ink::{Hue, Ink, Piece, Place, Row, piece};
use crate::text::markdown;
use std::time::{Duration, Instant};

/// The phases of a spinner, one each 300 ms.
const SPIN: [&str; 4] = ["·  ", "·· ", "···", " ··"];

/// After this long without an event of the agent, the status line says so (ACT-2).
pub(crate) const NO_NEWS: Duration = Duration::from_secs(60);

/// A part of a row: a piece of text, or a place that the draw fills.
enum Part {
    Text(Piece),
    At(Place),
}

/// A row of parts: each place is where the pieces before it end.
fn row_of(parts: Vec<Part>) -> Row {
    let (mut pieces, mut places, mut at) = (Vec::new(), Vec::new(), 0);
    for part in parts {
        match part {
            Part::Text(p) => {
                at += p.0.chars().count();
                pieces.push(p);
            }
            Part::At(place) => places.push((at, place)),
        }
    }
    Row { places, ..Row::of(pieces) }
}

/// The phase of a spinner that has turned for `e`.
fn spin(e: Duration) -> &'static str {
    SPIN[(e.as_millis() / 300) as usize % 4]
}

/// A spinner that turns since `since`, in the ink of the piece before it; with no start, one in
/// `ink` that has turned for `never`.
fn spinner(since: Option<Instant>, never: Duration, ink: Ink) -> Part {
    since.map_or_else(|| Part::Text(piece(spin(never), ink)), |at| Part::At(Place::Spin(at)))
}

/// What a place shows at `now`, with `key` the name of the key of an action (VIEW-8, KEYMAP-11).
pub fn fill(place: Place, now: Option<Instant>, key: impl Fn(&str) -> Option<String>) -> String {
    let since = |at: Instant| now.map_or(Duration::ZERO, |now| now.saturating_duration_since(at));
    match place {
        Place::Spin(at) => spin(since(at)).to_string(),
        Place::Secs(at) => since(at).as_secs().to_string(),
        Place::Quiet(at) if since(at) >= NO_NEWS => format!(" · no news for {} min", since(at).as_secs() / 60),
        Place::Quiet(_) => String::new(),
        Place::Key(action) => key(action).unwrap_or_default(),
    }
}

/// The columns that the status line keeps for the parts that the draw fills: the spinner and its
/// space, the seconds of a turn of up to 999 s, and, once the turn is quiet, the time since the
/// last news (ACT-2).
fn filled(quiet: bool) -> usize {
    let spinner = SPIN.iter().map(|phase| phase.chars().count()).max().unwrap_or(1) + 1;
    let parts = [" · 999 s"].into_iter().chain(quiet.then_some(" · no news for 99 min"));
    spinner + parts.map(|part| part.chars().count()).sum::<usize>()
}

/// The time at which the turn of `th` has had no news for `NO_NEWS`: the status line then gives
/// way to the time since the last news (ACT-2).
pub(crate) fn quiet_at(th: &Thread) -> Option<Instant> {
    th.busy.map(|start| th.news.unwrap_or(start) + NO_NEWS)
}

/// The status of a turn that runs at the width `w` and the time `now`: the step that runs now, or
/// `thinking`, the time of the turn, and the time since the last news when it is long (ACT-1,
/// ACT-2). Once the turn is quiet, a long step gives way: the line stays one row, and the time
/// since the last news shows whole (S81-62). The wake `quiet` lays it again then.
pub(crate) fn status(th: &Thread, w: usize, now: Instant) -> Option<Row> {
    let start = th.busy?;
    let step = if th.asking().is_some() { "waits for your answer".to_string() } else { running_step(th).map_or_else(|| "thinking".to_string(), step_label) };
    let quiet = quiet_at(th).is_some_and(|at| now >= at);
    let step = cut(step, w.saturating_sub(filled(quiet)).max(2));
    let text = |s: String| Part::Text(piece(s, Ink::default()));
    let parts = vec![Part::At(Place::Spin(start)), text(format!(" {step} · ")), Part::At(Place::Secs(start)), text(" s".into()), Part::At(Place::Quiet(th.news.unwrap_or(start)))];
    Some(row_of(parts).filled(Ink::of(Hue::Dim)))
}

/// `text` in at most `max` chars, its end replaced by `…` when it is longer.
fn cut(text: String, max: usize) -> String {
    if text.chars().count() <= max {
        return text;
    }
    text.chars().take(max.saturating_sub(1)).chain(std::iter::once('…')).collect()
}

/// The last step of the turn that has not ended: the index of the items names its run, with no
/// walk of the turn (BUDGET-1).
fn running_step(th: &Thread) -> Option<&ToolUse> {
    let Item::Tools { uses, .. } = th.items.get(th.items.running_run()?)? else { return None };
    uses.iter().rev().find(|u| !u.state.ended())
}

/// What a step does, as the status line says it: `reading docs/a.md`.
fn step_label(u: &ToolUse) -> String {
    let verb = match u.kind.as_str() {
        "read" => "reading",
        "edit" => "editing",
        "search" => "searching",
        "fetch" => "fetching",
        "execute" => "running",
        "think" => "thinking",
        "delete" => "deleting",
        "move" => "moving",
        _ => "using",
    };
    let what = u.info.place.clone().filter(|p| !p.is_empty()).unwrap_or_else(|| u.title.clone());
    format!("{verb} {what}")
}

/// The questions that wait for the end of the turn, at the width `w` (CLAUDE-66).
pub(crate) fn queue(th: &Thread, w: usize) -> Vec<Row> {
    let dim = Ink::of(Hue::Dim);
    th.queue.iter().flat_map(|q| markdown::wrap_rows(vec![piece(format!("queued › {}", with_labels(question_of(&q.question))), dim)], w, "", "         ")).collect()
}

/// A question with each chip as its label in marks, for one line of text.
fn with_labels(text: &str) -> String {
    use crate::core::shared::chip_text::{chip_ranges, label_of};
    let chars: Vec<char> = text.chars().collect();
    let (mut out, at) = chip_ranges(text).into_iter().fold((String::new(), 0), |(mut out, at), (a, b)| {
        out.extend(&chars[at..a]);
        out.push_str(&format!("[{}]", label_of(&chars[a + 1..b - 1].iter().collect::<String>())));
        (out, b)
    });
    out.extend(&chars[at..]);
    out
}

/// The state of a Claude Code session: what it does, with a spinner while it works that turns
/// since `born` (zendo started), and the key of the action `key` that shows it, whose name the
/// draw fills from the keymap (SESSIONS-20, KEYMAP-11).
pub(crate) fn session(cli: &str, state: crate::session::State, born: Option<Instant>, key: Option<&'static str>) -> Row {
    use crate::session::State;
    let dim = Ink::of(Hue::Dim);
    let mut parts = match state {
        State::Works => vec![Part::Text(piece(format!("{cli} works "), dim)), spinner(born, Duration::ZERO, dim)],
        State::Waits => vec![Part::Text(piece(format!("{cli} waits for you"), Ink::of(Hue::Acc)))],
        State::Idle => vec![Part::Text(piece(format!("{cli} is idle"), dim))],
    };
    match key {
        Some(action) => parts.extend([Part::Text(piece(" · ", dim)), Part::At(Place::Key(action)), Part::Text(piece(" shows it", dim))]),
        None => parts.push(Part::Text(piece("", dim))),
    }
    row_of(parts)
}

/// Lines of dim text, each wrapped at the width `w`: what the chat says with no item.
pub(crate) fn said(lines: &[String], w: usize) -> Vec<Row> {
    lines.iter().flat_map(|s| markdown::wrap_rows(vec![piece(s.clone(), Ink::of(Hue::Dim))], w, "", "")).collect()
}

/// The agent is down for the reason `why`, at the width `w`.
pub(crate) fn down(why: &str, w: usize) -> Vec<Row> {
    let text = format!("{why}. Run `zendo doctor` in a terminal to see why, then ask again. Log: .zendo/agent.log");
    markdown::wrap_rows(vec![piece(text, Ink::of(Hue::Del))], w, "", "")
}

/// The agent `name` starts, with a spinner that turns since the last key in the text; with no key,
/// one that has turned for ever.
pub(crate) fn starting(name: &str, since: Option<Instant>) -> Row {
    row_of(vec![Part::Text(piece(format!("starting {name} "), Ink::default())), spinner(since, Duration::MAX, Ink::default())]).filled(Ink::of(Hue::Dim))
}

#[cfg(test)]
#[path = "lay_after_tests.rs"]
mod tests;
