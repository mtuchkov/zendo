//! The rows of a run of tool calls in the chat with no theme: its line, the failed steps, and the
//! open steps with their input and output (docs/zendo/activity.md: ACT-6, ACT-8;
//! docs/zendo/interactivity.md: INTER-2; MODEL-7).
use crate::core::shared::ToolUse;
use crate::core::shared::agent::ToolState;
use crate::text::ink::{Hue, Ink, Row, piece};
use crate::text::markdown;
use std::time::Duration;

/// The verb of a kind of tool call in the line of a run.
pub(in crate::core) fn kind_verb(kind: &str) -> &str {
    match kind {
        "read" => "read",
        "edit" => "edit",
        "search" => "search",
        "fetch" => "fetch",
        "execute" => "shell",
        "think" => "think",
        "delete" => "delete",
        "move" => "move",
        _ => "tool",
    }
}

/// The line of a run of tool calls: how many of each kind; its time goes after it (`shown_time`).
fn summary(uses: &[ToolUse]) -> String {
    let mut counts: Vec<(String, usize)> = Vec::new();
    for u in uses {
        let v = kind_verb(&u.kind).to_string();
        match counts.iter_mut().find(|(k, _)| *k == v) {
            Some((_, n)) => *n += 1,
            None => counts.push((v, 1)),
        }
    }
    counts
        .iter()
        .map(|(k, n)| {
            if *n == 1 {
                format!("{k} · ")
            } else {
                format!("{k} {n} · ")
            }
        })
        .collect()
}

/// The time of a run of tools as its line shows it.
pub(in crate::core) fn shown_time(took: Duration) -> String {
    format!("{:.0} s", took.as_secs_f32())
}

/// The line of one step: its mark, its title, its exit code, and the error of a failed step.
fn step_text(u: &ToolUse) -> (&'static str, String) {
    let failed = u.state == ToolState::Failed;
    let mark = if u.open {
        "  ▾ "
    } else if failed {
        "  ✗ "
    } else {
        "  · "
    };
    let mut text = if u.title.is_empty() {
        u.info.place.clone().unwrap_or_default()
    } else {
        u.title.clone()
    };
    if let Some(code) = u.info.exit {
        text.push_str(&format!(" · exit {code}"));
    }
    if let Some(e) = u.info.error.as_ref().filter(|_| failed) {
        text.push_str(&format!(": {e}"));
    }
    (mark, text)
}

/// Under an open step: its input, then the last three lines of the output of a command, or the
/// first lines of another output, or its error (ACT-6, INTER-2).
fn step_body(u: &ToolUse, dim: Ink, w: usize) -> Vec<Row> {
    const FIRST: usize = 8;
    let shell = u.kind == "execute";
    let out = &u.info.output;
    let mut lines: Vec<String> = u
        .info
        .input
        .iter()
        .map(|i| {
            if shell {
                format!("$ {i}")
            } else {
                format!("in: {i}")
            }
        })
        .collect();
    if shell {
        lines.extend(out.iter().skip(out.len().saturating_sub(3)).cloned());
    } else {
        lines.extend(out.iter().take(FIRST).cloned());
        lines.extend((out.len() > FIRST).then(|| format!("… {} more lines", out.len() - FIRST)));
    }
    if out.is_empty() {
        lines.extend(u.info.error.clone());
    }
    if lines.is_empty() {
        lines.push(
            if u.state.ended() {
                "(no output)"
            } else {
                "(no output yet)"
            }
            .to_string(),
        );
    }
    lines
        .into_iter()
        .flat_map(|l| markdown::wrap_rows(vec![piece(l, dim)], w, "    │ ", "    │ "))
        .collect()
}

/// The rows of a run of tool calls with no theme, and the rows of its steps. A failed step shows
/// always, with the first line of its error (ACT-8); each step shows when it is open, and an open
/// step shows its body (INTER-2). The first row keeps a place for the time of the run: the layout
/// reads no clock (MODEL-7).
pub(in crate::core) fn tool_rows(
    uses: &[ToolUse],
    w: usize,
) -> (Vec<Row>, Vec<(usize, Option<usize>)>) {
    let dim = Ink::of(Hue::Dim);
    let head = summary(uses);
    let mut out = vec![Row {
        clock: Some(head.chars().count()),
        ..Row::whole(&head, dim)
    }];
    let mut rows = vec![(0, None)];
    for (j, u) in uses.iter().enumerate() {
        if !(u.open || u.state == ToolState::Failed) {
            continue;
        }
        rows.push((out.len(), Some(j)));
        let (mark, text) = step_text(u);
        out.extend(markdown::wrap_rows(vec![piece(text, dim)], w, mark, "    "));
        if u.open {
            out.extend(step_body(u, dim, w));
        }
    }
    (out, rows)
}
