//! The steps of a turn in the chat: the status line with the step that runs, the line of a run of
//! tool calls, the failed steps, and the open steps with their input and output
//! (docs/zendo/activity.md: ACT-1, ACT-2, ACT-6, ACT-8; docs/zendo/interactivity.md: INTER-2).
use super::*;
pub(crate) use crate::core::transcript::lay::steps::shown_time;
#[cfg(test)]
pub(crate) use crate::core::transcript::lay::steps::tool_rows;

/// After this long without an event of the agent, the status line says so (ACT-2).
const NO_NEWS: std::time::Duration = std::time::Duration::from_secs(60);

/// The status line of a turn: the step that runs now, or `thinking`, the time of the turn, and the
/// time since the last news when it is long (ACT-1, ACT-2).
pub(super) fn status_line(th: &crate::core::app::Thread, start: std::time::Instant, now: crate::core::app::At) -> String {
    let e = now.since(start);
    let step = if th.asking().is_some() { "waits for your answer".to_string() } else { running_step(th).map_or_else(|| "thinking".to_string(), step_label) };
    let mut s = format!("{} {step} · {} s", SPIN[(e.as_millis() / 300) as usize % 4], e.as_secs());
    let quiet = now.since(th.news.unwrap_or(start));
    if quiet >= NO_NEWS {
        s.push_str(&format!(" · no news for {} min", quiet.as_secs() / 60));
    }
    s
}

/// The last step of the turn that has not ended: the index of the items names its run, with no
/// walk of the turn (BUDGET-1).
fn running_step(th: &crate::core::app::Thread) -> Option<&crate::core::app::ToolUse> {
    let Item::Tools { uses, .. } = th.items.get(th.items.running_run()?)? else { return None };
    uses.iter().rev().find(|u| !u.state.ended())
}

/// What a step does, as the status line says it: `reading docs/a.md`.
fn step_label(u: &crate::core::app::ToolUse) -> String {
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
