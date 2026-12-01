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

/// A step that compares with "later than" is due one moment after its time.
const MOMENT: Duration = Duration::from_millis(1);

impl App {
    /// After each message: the steps that follow the state and the time. A timer message runs
    /// them always; other messages run them at most each `SETTLE_EVERY`, and the timer of
    /// `next_wake` runs them after the last one.
    pub(crate) fn after(&mut self, timer: bool) {
        let now = self.now.instant;
        if timer && crate::app::transcript_mouse::edge_drag(self).is_some() && self.wakes.edged.is_none_or(|at| now.saturating_duration_since(at) >= EDGE) {
            self.wakes.edged = Some(now);
            crate::app::transcript_mouse::edge_scroll(self);
        }
        if !timer && self.wakes.settled.is_some_and(|at| now.saturating_duration_since(at) < SETTLE_EVERY) {
            self.wakes.unsettled = true;
            return;
        }
        (self.wakes.settled, self.wakes.unsettled) = (Some(now), false);
        if self.held.late(self.now) {
            crate::app::held::play_held(self);
        }
        self.settle();
    }

    /// The time of the next change of the model that no other message brings; none: the model
    /// waits for no time. The runtime sends `Msg::Tick` at that time.
    pub fn next_wake(&self) -> Option<Instant> {
        let now = self.now.instant;
        let w = &self.wakes;
        let trailing = w.unsettled.then(|| w.settled.map_or(now, |at| at + SETTLE_EVERY));
        let edge = crate::app::transcript_mouse::edge_drag(self).map(|_| w.edged.map_or(now, |at| at + EDGE));
        let flash = self.status.ends_at().map(|at| at + MOMENT);
        let unsaved = self.docs.writer.mode() == Mode::Write && self.docs.writer.editor().dirty && w.autosaved != Some(self.docs.writer.last_edit());
        let autosave = unsaved.then(|| self.docs.writer.last_edit().map_or(now, |at| at + AUTOSAVE + MOMENT));
        let hold = self.agent.hold.and_then(|h| h.stopped).map(|at| at + crate::app::HOLD_AGAIN + MOMENT);
        let late = self.agent_late_at();
        // The hint of the tree goes by the time alone: its end is a wake (FILES-74).
        let hint = self.docs.files.view_hint_ends_at(now).map(|at| at + MOMENT);
        let timed = [trailing, edge, flash, autosave, self.agent.chat.due_at(), hold, self.peek_ends_at(), self.tree_stale_at(), self.worktree_recap_at(), crate::agent::work::recap_at(self), crate::agent::work::name_at(self), late, self.held.until(), hint];
        timed.into_iter().flatten().min()
    }

    /// The editor saves after a pause; the message of the status bar goes after its time.
    pub(crate) fn settle_times(&mut self) {
        if self.agent.chat.due(self.now.instant) {
            self.save_drafts();
        }
        if self.docs.writer.mode() == Mode::Write && self.docs.writer.editor().dirty && self.docs.writer.idle(self.now.instant) > AUTOSAVE {
            self.wakes.autosaved = Some(self.docs.writer.last_edit());
            self.save();
        }
        // A message whose time is over goes; the next that waits shows (ENV-7).
        self.status.update(crate::core::status::Msg::Tick(self.now.instant));
    }

    /// While something on the screen moves with the time and no message comes for it, the
    /// runtime draws again after this wait (VIEW-9): a blinking button, a spinner, the seconds
    /// of a turn, of a step or of a background process.
    pub fn frame_wait(&self) -> Option<Duration> {
        if self.attention.blinking() {
            return Some(Duration::from_millis(100));
        }
        let works = (0..crate::session::SLOTS).any(|n| self.agent.cli.state(n) == Some(crate::session::State::Works));
        let waits = self.agent.link.running() && !self.agent.link.ready();
        let moves = works || waits || self.agent.hold.is_some() || !self.bg.list.is_empty() || self.rekey.float().is_some() || self.agent.threads.values().any(|t| t.busy.is_some());
        moves.then_some(Duration::from_millis(250))
    }
}


