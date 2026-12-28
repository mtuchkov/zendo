//! The rows after the items of a thread with no theme (MODEL-7): the status of the turn, the queue,
//! the state of the Claude Code session and of the link to the agent, and what the chat says with
//! no item. What changes with the time or the keymap has a place in its row, which the draw fills
//! (VIEW-8, KEYMAP-11); a row with a place is not wrapped, so no count depends on the clock.
use super::question_of;
use crate::core::agent::conversation::transcript::Thread;
use crate::core::shared::session as crate_session;
use crate::core::shared::{Item, Outgoing, ToolUse};
use crate::text::ink::{Hue, Ink, Piece, Place, Row, piece};
use crate::text::markdown;
use std::iter;
use std::time::{Duration, Instant};

/// The phases of a spinner, one each 300 ms.
const SPIN: [&str; 4] = ["·  ", "·· ", "···", " ··"];

/// After this long without an event of the agent, the status line says so (ACT-2).
pub(in crate::core) const NO_NEWS: Duration = Duration::from_secs(60);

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
    Row {
        places,
        ..Row::of(pieces)
    }
}

/// The phase of a spinner that has turned for `e`: also the one of a language server on the tab
/// row (NAV-4).
pub(in crate::core) fn spin(e: Duration) -> &'static str {
    SPIN[(e.as_millis() / 300) as usize % 4]
}

/// A spinner that turns since `since`, in the ink of the piece before it; with no start, one in
/// `ink` that has turned for `never`.
fn spinner(since: Option<Instant>, never: Duration, ink: Ink) -> Part {
    since.map_or_else(
        || Part::Text(piece(spin(never), ink)),
        |at| Part::At(Place::Spin(at)),
    )
}

/// What a place shows at `now`, with `key` the name of the key of an action (VIEW-8, KEYMAP-11).
pub fn fill(place: Place, now: Option<Instant>, key: impl Fn(&str) -> Option<String>) -> String {
    let since = |at: Instant| now.map_or(Duration::ZERO, |now| now.saturating_duration_since(at));
    match place {
        Place::Spin(at) => spin(since(at)).to_string(),
        Place::Secs(at) => since(at).as_secs().to_string(),
        Place::Quiet(at) if since(at) >= NO_NEWS => {
            format!(" · no news for {} min", since(at).as_secs() / 60)
        }
        Place::QuietShort(at) if since(at) >= NO_NEWS => {
            format!(" · quiet {} min", since(at).as_secs() / 60)
        }
        Place::Quiet(_) | Place::QuietShort(_) => String::new(),
        Place::Key(action) => key(action).unwrap_or_default(),
    }
}

/// The fewest chars of a step that the status line shows; with less room, the step goes.
const STEP_AT_LEAST: usize = 6;

/// The line lays again at each message and wake; its numbers keep room for this much more time
/// (S81-80), and a wake comes before the room runs out (`room_ends_at`, S81-102).
const GROWTH: Duration = Duration::from_secs(3600);

/// The digits of `n`.
fn digits(n: u64) -> usize {
    n.checked_ilog10().map_or(1, |log| log as usize + 1)
}

/// The columns of the parts of the status line that the draw fills: the spinner and its space, the
/// seconds of the turn and their `s`, and, once the turn is quiet, the time since the last news,
/// with the room of their numbers an hour later (ACT-2, S81-80).
fn filled(secs: u64, quiet: Option<String>) -> usize {
    let spinner = SPIN
        .iter()
        .map(|phase| phase.chars().count())
        .max()
        .unwrap_or(1)
        + 1;
    spinner
        + digits(secs + GROWTH.as_secs())
        + " s".len()
        + quiet.map_or(0, |part| part.chars().count())
}

/// What the status line shows at the width `w`, with `secs` of the turn and `mins` with no news
/// once the turn is quiet: the step with the room that it has, none when it has too little, and
/// the long or the short form of the time without news. The step gives way first, then the long
/// form (ACT-2, S81-62).
fn fit_status(step: String, w: usize, secs: u64, mins: Option<u64>) -> (Option<String>, bool) {
    let long = mins.map(|mins| {
        format!(
            " · no news for {} min",
            "9".repeat(digits(mins + GROWTH.as_secs() / 60))
        )
    });
    let room = w.saturating_sub(filled(secs, long.clone()) + " · ".len());
    if room >= STEP_AT_LEAST || mins.is_none() {
        return (Some(cut(step, room.max(STEP_AT_LEAST))), false);
    }
    (None, w < filled(secs, long))
}

/// The time at which the turn of `th` has had no news for `NO_NEWS`: the status line then gives
/// way to the time since the last news (ACT-2).
pub(in crate::core) fn quiet_at(th: &Thread) -> Option<Instant> {
    th.busy.map(|start| th.news.unwrap_or(start) + NO_NEWS)
}

/// The time at which the numbers of the status line of the turn of `th`, laid at `now`, need more
/// room: the seconds of the turn, and the minutes without news once the turn is quiet, each one
/// `GROWTH` before it gets one more digit. A wake lays the line again then (ACT-2, S81-102).
pub(in crate::core) fn room_ends_at(th: &Thread, now: Instant) -> Option<Instant> {
    let start = th.busy?;
    // The time since `since` at which its count of `unit` plus the growth gets one more digit.
    let grows = |since: Instant, unit: u64| {
        let (n, growth) = (
            now.saturating_duration_since(since).as_secs() / unit,
            GROWTH.as_secs() / unit,
        );
        let more = 10u64.checked_pow(u32::try_from(digits(n + growth)).ok()?)?;
        Some(since + Duration::from_secs((more - growth).checked_mul(unit)?))
    };
    let quiet = quiet_at(th).is_some_and(|at| now >= at);
    let mins = quiet.then(|| grows(th.news.unwrap_or(start), 60)).flatten();
    grows(start, 1).into_iter().chain(mins).min()
}

/// The status of a turn that runs at the width `w` and the time `now`: the step that runs now, or
/// `thinking`, the time of the turn, and the time since the last news when it is long (ACT-1,
/// ACT-2). Once the turn is quiet, a long step gives way: the line stays one row, and the time
/// since the last news shows whole (S81-62). The wake `quiet` lays it again then.
pub(in crate::core::agent) fn status(th: &Thread, w: usize, now: Instant) -> Option<Row> {
    let start = th.busy?;
    let step = if th.asking().is_some() {
        "waits for your answer".to_string()
    } else {
        running_step(th).map_or_else(|| "thinking".to_string(), step_label)
    };
    let quiet = quiet_at(th).is_some_and(|at| now >= at);
    let news = th.news.unwrap_or(start);
    let mins = quiet.then(|| now.saturating_duration_since(news).as_secs() / 60);
    let (step, short) = fit_status(
        step,
        w,
        now.saturating_duration_since(start).as_secs(),
        mins,
    );
    let text = |s: String| Part::Text(piece(s, Ink::default()));
    let step = step.map_or_else(|| " ".to_string(), |step| format!(" {step} · "));
    let parts = vec![
        Part::At(Place::Spin(start)),
        text(step),
        Part::At(Place::Secs(start)),
        text(" s".into()),
        Part::At(if short {
            Place::QuietShort(news)
        } else {
            Place::Quiet(news)
        }),
    ];
    Some(row_of(parts).filled(Ink::of(Hue::Dim)))
}

/// `text` in at most `max` chars, its end replaced by `…` when it is longer.
fn cut(text: String, max: usize) -> String {
    if text.chars().count() <= max {
        return text;
    }
    text.chars()
        .take(max.saturating_sub(1))
        .chain(iter::once('…'))
        .collect()
}

/// The last step of the turn that has not ended: the index of the items names its run, with no
/// walk of the turn (BUDGET-1).
fn running_step(th: &Thread) -> Option<&ToolUse> {
    let Item::Tools { uses, .. } = th.items.get(th.items.running_run()?)? else {
        return None;
    };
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
    let what = u
        .info
        .place
        .clone()
        .filter(|p| !p.is_empty())
        .unwrap_or_else(|| u.title.clone());
    format!("{verb} {what}")
}

/// The messages that wait, in the order sent, at the width `w`: `↪ next step` for a message that
/// the agent holds (INTER-6), `queued` for one that zendo holds (CLAUDE-66, INTER-8).
pub(in crate::core::agent) fn queue(th: &Thread, w: usize) -> Vec<Row> {
    let dim = Ink::of(Hue::Dim);
    let later = th.queue.iter().map(|q| (q, false));
    let mut waiting: Vec<(&Outgoing, bool)> = th.steering().chain(later).collect();
    waiting.sort_by_key(|(o, _)| o.n);
    waiting
        .into_iter()
        .flat_map(|(q, agent)| {
            let mark = if agent { "↪ next step" } else { "queued" };
            markdown::wrap_rows(
                vec![piece(
                    format!("{mark} › {}", with_labels(question_of(&q.question))),
                    dim,
                )],
                w,
                "",
                "         ",
            )
        })
        .collect()
}

/// A question with each chip as its label in marks, for one line of text.
fn with_labels(text: &str) -> String {
    use crate::core::shared::chip_text::{chip_ranges, label_of};
    let chars: Vec<char> = text.chars().collect();
    let (mut out, at) =
        chip_ranges(text)
            .into_iter()
            .fold((String::new(), 0), |(mut out, at), (a, b)| {
                out.extend(&chars[at..a]);
                out.push_str(&format!(
                    "[{}]",
                    label_of(&chars[a + 1..b - 1].iter().collect::<String>())
                ));
                (out, b)
            });
    out.extend(&chars[at..]);
    out
}

/// The state of a Claude Code session: what it does, with a spinner while it works that turns
/// since `born` (zendo started), and the key of the action `key` that shows it, whose name the
/// draw fills from the keymap (SESSIONS-20, KEYMAP-11).
pub(in crate::core::agent) fn session(
    cli: &str,
    state: crate_session::State,
    born: Option<Instant>,
    key: Option<&'static str>,
) -> Row {
    use crate::core::shared::session::State;
    let dim = Ink::of(Hue::Dim);
    let mut parts = match state {
        State::Works => vec![
            Part::Text(piece(format!("{cli} works "), dim)),
            spinner(born, Duration::ZERO, dim),
        ],
        State::Waits => vec![Part::Text(piece(
            format!("{cli} waits for you"),
            Ink::of(Hue::Acc),
        ))],
        State::Idle => vec![Part::Text(piece(format!("{cli} is idle"), dim))],
    };
    match key {
        Some(action) => parts.extend([
            Part::Text(piece(" · ", dim)),
            Part::At(Place::Key(action)),
            Part::Text(piece(" shows it", dim)),
        ]),
        None => parts.push(Part::Text(piece("", dim))),
    }
    row_of(parts)
}

/// Lines of dim text, each wrapped at the width `w`: what the chat says with no item.
pub(in crate::core::agent) fn said(lines: &[String], w: usize) -> Vec<Row> {
    lines
        .iter()
        .flat_map(|s| markdown::wrap_rows(vec![piece(s.clone(), Ink::of(Hue::Dim))], w, "", ""))
        .collect()
}

/// The agent is down for the reason `why`, at the width `w`.
pub(in crate::core::agent) fn down(why: &str, w: usize) -> Vec<Row> {
    let text = format!(
        "{why}. Run `zendo doctor` in a terminal to see why, then ask again. Log: .zendo/agent.log"
    );
    markdown::wrap_rows(vec![piece(text, Ink::of(Hue::Del))], w, "", "")
}

/// The agent `name` starts, with a spinner that turns since the last key in the text; with no key,
/// one that has turned for ever.
pub(in crate::core::agent) fn starting(name: &str, since: Option<Instant>) -> Row {
    row_of(vec![
        Part::Text(piece(format!("starting {name} "), Ink::default())),
        spinner(since, Duration::MAX, Ink::default()),
    ])
    .filled(Ink::of(Hue::Dim))
}

#[cfg(test)]
#[path = "lay_after_tests.rs"]
mod tests;
