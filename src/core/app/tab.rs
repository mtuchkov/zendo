//! `tab`: the next pane. The chat input and its transcript are a pair (CLAUDE-36): the first `tab`
//! of a run goes to the other pane of the pair. More `tab`s go around the panes, and come back into
//! the chat at the pane where the run started. Another key, a click, or a pause starts a new run.
use super::*;
use crate::keys::Pane;

/// A pause between two `tab`s this long starts a new run.
pub const TAB_PAUSE: Duration = Duration::from_secs(2);

/// The run of `tab`s that goes on.
#[derive(Clone, Debug, Default)]
pub struct TabRun {
    /// The time of the last `tab`, while no other key or click came after it. A test of the
    /// pause moves it back: no message tells a time in the past yet (plan S13a, step 3).
    pub at: Option<Instant>,
    /// The time of the `tab` before the key that comes now.
    last: Option<Instant>,
    /// The run started in the transcript.
    from_transcript: bool,
}

/// A message of the run of `tab`s.
#[derive(Clone, Copy, Debug)]
pub enum Msg {
    /// A key comes: only a `tab` keeps the run.
    Key,
    /// A click or a paste ends the run.
    End,
    /// A `tab` in `pane` at `now`: the run goes on, or a new one starts there.
    Tab { pane: Pane, now: Instant },
}

impl TabRun {
    pub fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Key => self.last = self.at.take(),
            Msg::End => (self.at, self.last) = (None, None),
            Msg::Tab { pane, now } => drop(self.step(pane, now)),
        }
    }

    /// The run started in the transcript.
    pub fn from_transcript(&self) -> bool {
        self.from_transcript
    }

    /// A `tab` in `pane`: continue the run, or start a new one there. True when the run started
    /// in the transcript.
    fn step(&mut self, pane: Pane, now: Instant) -> bool {
        if self.last.is_none_or(|t| now.saturating_duration_since(t) >= TAB_PAUSE) {
            self.from_transcript = pane == Pane::Transcript;
        }
        self.at = Some(now);
        self.from_transcript
    }
}

/// `tab` in `pane`.
pub(crate) fn tab(app: &mut App, cmds: &mut Commands, pane: Pane) {
    app.tab_run.update(Msg::Tab { pane, now: app.now.instant });
    let from_transcript = app.tab_run.from_transcript();
    let in_chat = matches!(pane, Pane::Chat | Pane::Transcript);
    // The pane of the pair where the run comes into the chat goes on to its sister.
    if in_chat && (pane == Pane::Transcript) == from_transcript {
        return show_transcript(app, cmds, pane == Pane::Chat);
    }
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::core::app::ViewMsg::Focus(false)));
    crate::core::app::input::next_pane(app);
    if app.focus != Focus::Claude {
        return;
    }
    if in_chat {
        // No other pane on screen.
        app.focus = Focus::Note;
    } else {
        show_transcript(app, cmds, from_transcript);
    }
}

fn show_transcript(app: &mut App, cmds: &mut Commands, on: bool) {
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::core::app::ViewMsg::Focus(on)));
}
