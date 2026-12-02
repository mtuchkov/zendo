//! Time in the core (VIEW-11, KEYMAP-9): the model tells the time of its next timed change, and
//! the runtime sends one timer message then. No message comes while nothing changes (SUB-3):
//! the core has no interval and does not poll.
use super::*;

/// While messages come, the steps that follow the state run at most this often; a timer runs
/// them after the last message of a burst.
pub const SETTLE_EVERY: Duration = Duration::from_millis(250);
/// A message of the status bar shows this long.
/// The editor saves this long after the last change of the text.
const AUTOSAVE: Duration = Duration::from_millis(1500);
/// A drag at the edge of the transcript scrolls one row in this time (PANES-52).
const EDGE: Duration = Duration::from_millis(100);

/// What the model keeps of its timed steps.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wakes {
    /// The time of the last run of the steps that follow the state.
    settled: Option<Instant>,
    /// A message came since then.
    unsettled: bool,
    /// The last row that a drag at the edge scrolled.
    edged: Option<Instant>,
    /// The change of the text that the editor tried to save after its pause: a text that cannot
    /// be saved, such as an empty new note, is not tried again until it changes.
    autosaved: Option<Option<Instant>>,
}

/// A document loads this long before its name shimmers (DOC-13).
pub const SHIMMER_AFTER: Duration = Duration::from_millis(100);

/// A step that compares with "later than" is due one moment after its time.
const MOMENT: Duration = Duration::from_millis(1);

/// After each message: the steps that follow the state and the time. A timer message runs
/// them always; other messages run them at most each `SETTLE_EVERY`, and the timer of
/// `next_wake` runs them after the last one.
pub(crate) fn after(app: &mut App, cmds: &mut Commands, timer: bool) {
    let now = app.now.instant;
    if timer && crate::core::app::transcript_mouse::edge_drag(app).is_some() && app.wakes.edged.is_none_or(|at| now.saturating_duration_since(at) >= EDGE) {
        app.wakes.edged = Some(now);
        crate::core::app::transcript_mouse::edge_scroll(app, cmds);
    }
    if !timer && app.wakes.settled.is_some_and(|at| now.saturating_duration_since(at) < SETTLE_EVERY) {
        app.wakes.unsettled = true;
        return;
    }
    (app.wakes.settled, app.wakes.unsettled) = (Some(now), false);
    if app.held.late(app.now) {
        crate::core::app::held::play_held(app, cmds);
    }
    crate::core::app::files::settle(app, cmds);
}

/// The time of the next change of the model that no other message brings; none: the model
/// waits for no time. The runtime sends `Msg::Tick` at that time.
pub fn next_wake(app: &App) -> Option<Instant> {
    let now = app.now.instant;
    let w = &app.wakes;
    let trailing = w.unsettled.then(|| w.settled.map_or(now, |at| at + SETTLE_EVERY));
    let edge = crate::core::app::transcript_mouse::edge_drag(app).map(|_| w.edged.map_or(now, |at| at + EDGE));
    let flash = app.status.ends_at().map(|at| at + MOMENT);
    let unsaved = app.docs.writer.mode() == Mode::Write && app.docs.writer.editor().dirty && w.autosaved != Some(app.docs.writer.last_edit());
    let autosave = unsaved.then(|| app.docs.writer.last_edit().map_or(now, |at| at + AUTOSAVE + MOMENT));
    let hold = app.agent.hold.and_then(|h| h.stopped()).map(|at| at + crate::core::app::HOLD_AGAIN + MOMENT);
    let late = crate::core::app::info::agent_late_at(app);
    // The hint of the tree goes by the time alone: its end is a wake (FILES-74).
    let hint = app.docs.files.view_hint_ends_at(now).map(|at| at + MOMENT);
    // A new width while a document loads asks for its wrap once it stays (DOC-14).
    let rewrap = app.docs.files.rewrap_at().map(|at| at + MOMENT);
    let timed = [rewrap, trailing, edge, flash, autosave, app.agent.chat.due_at(), hold, crate::core::app::version::peek_ends_at(app), crate::core::app::tree::tree_stale_at(app), crate::core::app::worktree::worktree_recap_at(app), crate::core::work::recap_at(app), crate::core::work::name_at(app), late, app.held.until(), hint];
    timed.into_iter().flatten().min()
}

/// The editor saves after a pause; the message of the status bar goes after its time.
pub(crate) fn settle_times(app: &mut App, cmds: &mut Commands) {
    if app.agent.chat.due(app.now.instant) {
        crate::core::app::chat::save_drafts(app, cmds);
    }
    if app.docs.writer.mode() == Mode::Write && app.docs.writer.editor().dirty && app.docs.writer.idle(app.now.instant) > AUTOSAVE {
        app.wakes.autosaved = Some(app.docs.writer.last_edit());
        crate::core::app::files::save(app, cmds);
    }
    // A message whose time is over goes; the next that waits shows (ENV-7).
    app.status.update(crate::core::status::Msg::Tick(app.now.instant));
}

/// While something on the screen moves with the time and no message comes for it, the
/// runtime draws again after this wait (VIEW-9): a blinking button, a spinner, the seconds
/// of a turn, of a step or of a background process, the name of a document that loads.
pub fn frame_wait(app: &App) -> Option<Duration> {
    // The name of a document that loads shimmers after 100 ms: the first frame then (DOC-13).
    if let Some((_, since)) = app.docs.files.loading() {
        let shows = since + SHIMMER_AFTER;
        // The time of the model stays while frames come with no message: once the name shows, a
        // frame each 60 ms (VIEW-9).
        let left = shows.saturating_duration_since(app.now.instant);
        return Some(if left.is_zero() { Duration::from_millis(60) } else { left.min(Duration::from_millis(60)) });
    }
    if app.attention.blinking() {
        return Some(Duration::from_millis(100));
    }
    let works = (0..crate::session::SLOTS).any(|n| app.agent.cli.state(n) == Some(crate::session::State::Works));
    let waits = app.agent.link.running() && !app.agent.link.ready();
    let moves = works || waits || app.agent.hold.is_some() || !app.bg.list().is_empty() || app.rekey.float().is_some() || app.agent.threads.values().any(|t| t.busy.is_some());
    moves.then_some(Duration::from_millis(250))
}


