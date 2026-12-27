//! The tool calls of the agent in the transcript (docs/zendo/activity.md: ACT-1, ACT-8): a new
//! call joins the run of tools at the end, an update changes the known call, found by its ID with
//! no walk of the items (BUDGET-1).
use super::{Item, Out, Thread, Threads, ToolState, ToolUse};
use std::time::Instant;

/// A new tool call joins the run of tools at the end; an update changes the known call, and a
/// call only goes forward.
pub(super) fn tool_call(
    threads: &mut Threads,
    key: &str,
    mut new: ToolUse,
    now: Instant,
) -> Option<Out> {
    let done = new.state == ToolState::Done;
    new.started = Some(now);
    let t = threads.entry(key);
    match t.items.tool(&new.id) {
        Some(i) => {
            t.items.change(i, |_| true, |it| update_tool(it, new));
        }
        // An update for a call we never saw (e.g. the edit behind a proposal).
        None if new.title.is_empty() => {}
        None => join_tool(t, new, now),
    }
    done.then_some(Out::Reload)
}

/// The update `new` of the known call in the run of tools `it`.
fn update_tool(it: &mut Item, new: ToolUse) {
    let Item::Tools { uses, .. } = it else { return };
    let Some(u) = uses.iter_mut().find(|u| u.id == new.id) else {
        return;
    };
    if !new.title.is_empty() {
        u.title = new.title;
    }
    if !new.kind.is_empty() {
        u.kind = new.kind;
    }
    // An update without a status keeps the state.
    if new.state != ToolState::Pending {
        u.state = new.state;
    }
    u.info.merge(new.info);
}

/// The new call `new` joins the run of tools at the end of the thread, or starts one.
pub(super) fn join_tool(t: &mut Thread, new: ToolUse, now: Instant) {
    if !matches!(t.items.last(), Some(Item::Tools { .. })) {
        return t.push(
            Item::Tools {
                uses: vec![new],
                started: now,
                took: None,
            },
            now,
        );
    }
    t.items.change_last(
        |_| true,
        |it| {
            if let Item::Tools { uses, .. } = it {
                uses.push(new)
            }
        },
    );
}
