//! Time in the core (VIEW-11, KEYMAP-9): the model tells the time of its next timed change, and
//! the runtime sends one timer message then. No message comes while nothing changes (SUB-3):
//! the core has no interval and does not poll.
use super::{App, Commands, Duration, Instant, PointerMsg, held};
use crate::core::agent;
use crate::core::agent::lay;
use crate::core::app::code_nav::{hover, occurrences};
use crate::core::app::shown;
use crate::core::app::{
    cli, events, files, files_apply, fit, info, lsp, overlays, pointer, syntax_question, tree,
    version, work, worktree, write_large,
};
use crate::core::docs;
use crate::core::screen::status;
use crate::core::shared::session;
use crate::core::shared::session::SLOTS;

/// While messages come, the steps that follow the state run at most this often; a timer runs
/// them after the last message of a burst.
pub const SETTLE_EVERY: Duration = Duration::from_millis(250);
/// The editor saves this long after the last change of the text.
const AUTOSAVE: Duration = Duration::from_millis(1500);
/// A drag at the edge of the transcript scrolls one row in this time (PANES-52).
const EDGE: Duration = Duration::from_millis(100);
/// A write shows in the status bar once it has run this long: a save that ends sooner does not
/// cover the status bar for a frame (WRITE-4, S76-50).
pub const SAVING_AFTER: Duration = Duration::from_millis(300);

/// What the model keeps of its timed steps.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wakes {
    /// The time of the last run of the steps that follow the state.
    settled: Option<Instant>,
    /// A message came since then.
    unsettled: bool,
    /// The last row that a drag at the edge scrolled.
    edged: Option<Instant>,
    /// The direction of the drag at the edge of the transcript, as the pointer told it (PANES-52).
    edge: Option<isize>,
    /// The change of the text that the editor tried to save after its pause: a text that cannot
    /// be saved, such as an empty new note, is not tried again until it changes.
    autosaved: Option<Option<Instant>>,
    /// Since when writes run or wait with no pause (WRITE-4).
    writing: Option<Instant>,
    /// The last edit of a large document in write mode: its autosave waits for a pause.
    pub(in crate::core) large_edited: Option<Instant>,
}

/// A drag at the edge of the transcript started, turned or ended: its timer follows it (PANES-52).
pub(in crate::core) fn edge_drag(app: &mut App, edge: Option<isize>) {
    app.wakes.edge = edge;
}

/// The end of each step: since when writes run or wait, while they do (WRITE-4, S76-50).
pub(in crate::core) fn follow_writes(app: &mut App) {
    let now = app.now.instant;
    app.wakes.writing = (!cli::writes_done(app)).then(|| app.wakes.writing.unwrap_or(now));
}

/// A write has run or waited for `SAVING_AFTER`, or the quit waits for it: the status bar shows
/// it (WRITE-4, WRITE-7).
pub fn saving_shows(app: &App) -> bool {
    app.wakes
        .writing
        .is_some_and(|since| app.quit || app.now.instant >= since + SAVING_AFTER)
}

/// A document loads this long before its name shimmers (DOC-13).
pub const SHIMMER_AFTER: Duration = Duration::from_millis(100);

/// A step that compares with "later than" is due one moment after its time.
const MOMENT: Duration = Duration::from_millis(1);

/// After each message: the steps that follow the state and the time. A timer message runs
/// them always; other messages run them at most each `SETTLE_EVERY`, and the timer of
/// `next_wake` runs them after the last one.
pub(in crate::core) fn after(app: &mut App, cmds: &mut Commands, timer: bool) {
    let now = app.now.instant;
    if timer
        && app.wakes.edge.is_some()
        && app
            .wakes
            .edged
            .is_none_or(|at| now.saturating_duration_since(at) >= EDGE)
    {
        app.wakes.edged = Some(now);
        pointer::pointer_msg(app, cmds, PointerMsg::Pulse);
    }
    // Only a timer message moves the scroll of the transcript to the end (PANES-65).
    if timer
        && follow_at(app).is_some()
        && let Some(height) = fit::pane_height(app)
    {
        let now = app.now.instant;
        events::agent_msg(app, cmds, agent::Msg::view_follow(height, now));
    }
    if !timer
        && app
            .wakes
            .settled
            .is_some_and(|at| now.saturating_duration_since(at) < SETTLE_EVERY)
    {
        app.wakes.unsettled = true;
        return;
    }
    (app.wakes.settled, app.wakes.unsettled) = (Some(now), false);
    if matches!(app.held.update(held::Ask::Late(app.now)), held::Told::Play) {
        held::play_held(app, cmds);
    }
    files::settle(app, cmds);
}

/// The time at which the turn of the chat that shows gets quiet, while it is not yet: its status
/// line is laid again then (ACT-2, S81-62).
fn quiet_at(app: &App) -> Option<Instant> {
    let th = app.agent.threads().get(&info::key(app))?;
    lay::quiet_at(th)
        .filter(|at| *at > app.now.instant)
        .map(|at| at + MOMENT)
}

/// The time at which the numbers of the status line of the turn of the chat that shows need more
/// room: the line is laid again then (ACT-2, S81-102).
fn room_at(app: &App) -> Option<Instant> {
    let th = app.agent.threads().get(&info::key(app))?;
    lay::room_ends_at(th, app.now.instant)
}

/// The time of the next row of the scroll of the chat transcript to the end, while the chat pane
/// shows it: a pane that does not show gets no fit, and so no timer (PANES-65).
fn follow_at(app: &App) -> Option<Instant> {
    let at = app.agent.follow_at(app.now.instant)?;
    fit::pane_height(app).map(|_| at)
}

/// The time of the next change of the model that no other message brings; none: the model
/// waits for no time. The runtime sends `Msg::Tick` at that time.
pub fn next_wake(app: &App) -> Option<Instant> {
    timers(app).into_iter().filter_map(|(_, at)| at).min()
}

/// Each timed change of the model by its name, with its time while the model waits for it. A
/// change that is not in this list gets no timer message (VIEW-11).
pub fn timers(app: &App) -> [(&'static str, Option<Instant>); 24] {
    let now = app.now.instant;
    let w = &app.wakes;
    let trailing = w
        .unsettled
        .then(|| w.settled.map_or(now, |at| at + SETTLE_EVERY));
    let edge = w.edge.map(|_| w.edged.map_or(now, |at| at + EDGE));
    let flash = app.status.ends_at().map(|at| at + MOMENT);
    // While the quit waits no key edits the text, which its quit saved: no autosave starts then;
    // only try again of the window of the quit writes it again (WRITE-7, WRITE-45).
    let unsaved = !app.quit
        && app.docs.writing()
        && app.docs.edit_dirty()
        && w.autosaved != Some(app.docs.last_edit());
    let autosave = unsaved
        .then(|| {
            app.docs
                .last_edit()
                .map_or(now, |at| at + AUTOSAVE + MOMENT)
        })
        .or_else(|| write_large::autosave_at(app, AUTOSAVE + MOMENT).filter(|_| !app.quit));
    let hold = app.agent.hold_again_at().map(|at| at + MOMENT);
    // The hint of the tree goes by the time alone: its end is a wake (FILES-74).
    let hint = app
        .docs
        .tree_view()
        .hint_until
        .filter(|t| now < *t)
        .map(|at| at + MOMENT);
    // A new width while a document loads asks for its wrap once it stays (DOC-14).
    let rewrap = app.docs.library_view().rewrap_at.map(|at| at + MOMENT);
    [
        ("rewrap", rewrap),
        ("settle", trailing),
        ("edge", edge),
        ("flash", flash),
        ("autosave", autosave),
        ("drafts", app.agent.drafts_due_at()),
        ("hold", hold),
        ("peek", version::peek_ends_at(app)),
        ("tree", tree::tree_stale_at(app)),
        ("worktree recap", worktree::worktree_recap_at(app)),
        ("recap", work::recap_at(app)),
        ("name", work::name_at(app)),
        ("agent late", info::agent_late_at(app)),
        ("held input", app.held.until()),
        ("tree hint", hint),
        ("quiet", quiet_at(app)),
        ("status room", room_at(app)),
        ("follow", follow_at(app)),
        (
            "saving",
            w.writing
                .map(|since| since + SAVING_AFTER)
                .filter(|at| *at > now),
        ),
        ("language server", lsp::wake_at(app)),
        ("hover", hover::due_at(app)),
        ("occurrences", occurrences::due_at(app)),
        // The question about the syntaxes waits for a pause of the keys (SYNTAX-2).
        ("syntaxes", syntax_question::due(app).map(|at| at + MOMENT)),
        // The line of the wait of the quit counts its seconds and offers the quit key (WRITE-41,
        // WRITE-42).
        ("quit wait", app.leaving.wake_at()),
    ]
}

/// The editor saves after a pause; the message of the status bar goes after its time.
pub(in crate::core) fn settle_times(app: &mut App, cmds: &mut Commands) {
    // Drafts that are due go to the state (`agent_said`).
    events::agent_msg(app, cmds, agent::Msg::chat_tick());
    // While the quit waits, no autosave starts (WRITE-7, WRITE-45).
    if !app.quit {
        let autosave = docs::Msg::Wish(docs::Wish::Autosave(AUTOSAVE));
        for out in shown::docs(app, autosave) {
            if let docs::Out::Autosave(last_edit) = out {
                app.wakes.autosaved = Some(last_edit);
                files::save(app, cmds);
            } else {
                files_apply::docs_said(app, cmds, out);
            }
        }
        write_large::autosave(app, cmds, AUTOSAVE);
    }
    // A message whose time is over goes; the next that waits shows (ENV-7).
    app.status.update(status::Msg::Tick, app.now.instant);
}

/// While something on the screen moves with the time and no message comes for it, the
/// runtime draws again after this wait (VIEW-9): a blinking button, a spinner, the seconds
/// of a turn, of a step or of a background process, the name of a document that loads.
pub fn frame_wait(app: &App) -> Option<Duration> {
    // The name of a document that loads shimmers after 100 ms: a frame each 60 ms while it loads.
    // The time of the model stays while frames come with no message, so the wait does not count
    // from it (DOC-13, VIEW-9).
    if app.docs.library_view().opening.is_some() {
        return Some(Duration::from_millis(60));
    }
    if app.sound.blinking() {
        return Some(Duration::from_millis(100));
    }
    let works = (0..SLOTS).any(|n| app.agent.slot_state(n) == Some(session::State::Works));
    let moves = works
        || app.agent.agent_starts()
        || app.agent.hold().is_some()
        || app.agent.processes_run()
        || app.overlays.has(overlays::Overlay::KeyFloat)
        || app.agent.answers()
        || lsp::animates(app);
    moves.then_some(Duration::from_millis(250))
}
