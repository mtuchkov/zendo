//! The events of the actions: what the dispatch of a key or of the mouse tells the telemetry log
//! (docs/zendo/usage.md, docs/zendo/telemetry.md) and the measurements (docs/zendo/responsiveness.md,
//! RESP-2).
use super::{App, Cmd, Commands, Region, SESSIONS, SafeCmd};
use crate::core::shared::telemetry::Trigger;
use crate::keys::{GlobalAct, Pane};
use crate::responsiveness;
use crate::responsiveness::Work;
use std::collections::BTreeSet;

/// The global actions that choose what the chat pane shows: an agent session or a terminal.
pub(in crate::core) fn session_action(act: GlobalAct) -> bool {
    use crate::keys::GlobalAct::{
        NextSession, PrevSession, Session0, Session1, Session2, Session3, Session4, Terminal,
        TerminalRun,
    };
    matches!(
        act,
        NextSession
            | PrevSession
            | Terminal
            | TerminalRun
            | Session0
            | Session1
            | Session2
            | Session3
            | Session4
    )
}

/// An input event came; the time of its message is the time at which the input thread read
/// it: the time of its actions starts there (RESP-1).
pub(in crate::core) fn input_read(app: &mut App) {
    let works = in_flight(app);
    app.responsiveness.input(app.now.instant, &works);
}

/// The runtime builds a frame after messages: it shows the results of the actions whose work
/// ended (FRAME-7).
pub(in crate::core) fn framed(app: &mut App) {
    let works = in_flight(app);
    app.responsiveness.framed(&works);
}

/// The number of the last frame after messages (FRAME-6): the frame that a write shows.
pub fn frames(app: &App) -> u64 {
    app.responsiveness.frames()
}

/// The writer wrote, at the time of this message, a frame not older than frame `frame`: the
/// actions whose result it shows get their times (RESP-1, FRAME-7).
pub(in crate::core) fn drawn(app: &mut App, cmds: &mut Commands, frame: u64) {
    app.responsiveness.drawn(stamp(app), frame);
    record(app, cmds);
}

/// At the exit: the actions that still wait get their events, with no time (RESP-9); the
/// runtime writes the log (TELEM-9).
pub fn end_actions(app: &mut App, cmds: &mut Commands) {
    app.responsiveness.end(stamp(app));
    record(app, cmds);
}

/// A key ran the action `act` of the keymap pane `pane` (USAGE-1, USAGE-7).
pub(in crate::core) fn did(app: &mut App, cmds: &mut Commands, pane: Pane, act: &str) {
    ran(app, cmds, pane, act, Trigger::Key);
}

/// A key ran the action `act` of `[chat]` outside the chat input: in the transcript (USAGE-1).
pub(in crate::core) fn did_in_chat(app: &mut App, cmds: &mut Commands, act: &str) {
    did(app, cmds, Pane::Chat, act);
}

/// A key ran the action of `pane` that it has there, if it has one.
pub(in crate::core) fn did_some(app: &mut App, cmds: &mut Commands, pane: Pane, act: Option<&str>) {
    if let Some(a) = act {
        did(app, cmds, pane, a);
    }
}

/// The mouse did what the action `act` of `pane` does (USAGE-1).
pub(in crate::core) fn did_by_mouse(app: &mut App, cmds: &mut Commands, pane: Pane, act: &str) {
    ran(app, cmds, pane, act, Trigger::Mouse);
}

/// The mouse selection is final: a copy, or with alt the text for the chat (PANES-44). The
/// pane is the one whose keymap has that action for the text under the mouse.
pub(in crate::core) fn count_selection(
    app: &mut App,
    cmds: &mut Commands,
    region: Region,
    to_chat: bool,
) {
    let pane = match region {
        Region::Note if app.shown.docs.writing => Pane::Write,
        Region::Note | Region::Hover => Pane::Read,
        Region::Panel => Pane::Transcript,
        Region::Delta => Pane::Delta,
    };
    did_by_mouse(
        app,
        cmds,
        pane,
        if to_chat { "add_to_chat" } else { "copy" },
    );
}

/// A click on the button of an agent session or of the `F5` terminal.
pub(in crate::core) fn count_session_button(app: &mut App, cmds: &mut Commands, n: usize) {
    let act = if n < SESSIONS {
        format!("session_{n}")
    } else {
        "terminal".to_string()
    };
    if n <= SESSIONS {
        did_by_mouse(app, cmds, Pane::Global, &act);
    }
}

/// The time of this step for the measurements.
fn stamp(app: &App) -> responsiveness::Stamp {
    responsiveness::Stamp {
        instant: app.now.instant,
        wall: app.now.local.with_timezone(&chrono::Utc),
    }
}

/// The events of the actions that ended go to the log, which the runtime writes (TELEM-1).
fn record(app: &mut App, cmds: &mut Commands) {
    let events = app
        .responsiveness
        .take()
        .into_iter()
        .map(|event| Cmd::Safe(SafeCmd::Record(event)));
    cmds.root.extend(events);
}

/// The work in the background that the user waits for: the walk and the search of the find
/// panel, and the answer to each question of each thread.
fn in_flight(app: &App) -> BTreeSet<Work> {
    let find = app.docs.find_view();
    let walk = find.walking.then_some(Work::Walk);
    let search = find.searching.map(Work::Search);
    let answers = app
        .agent
        .threads()
        .values()
        .flat_map(|t| t.waiting())
        .map(Work::Answer);
    walk.into_iter().chain(search).chain(answers).collect()
}

/// The one place that every action of the keymap passes: its event and its time (USAGE-1,
/// RESP-1, RESP-2).
fn ran(app: &mut App, cmds: &mut Commands, pane: Pane, act: &str, trigger: Trigger) {
    app.responsiveness.ran(pane, act, trigger, stamp(app));
    record(app, cmds);
}
