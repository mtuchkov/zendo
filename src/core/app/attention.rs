//! The attention component in the app (docs/zendo/attention.md): the parent tells it whether the
//! user sees a slot, and makes its call a chime in the music or the bell (COMP-3, COMP-7).
use super::*;
use crate::core::attention::{Msg as AttentionMsg, Out as AttentionOut};

/// The user sees session slot `n`: it is on the screen, or the chat of its agent session is, and
/// the terminal has the focus (ATTN-11).
pub(crate) fn sees(app: &App, n: usize) -> bool {
    let chat = app.agent.view.shown() && !app.picker.open;
    let shown = match app.agent.cli.view {
        Some(v) => v == n,
        None => chat && app.agent.cli.pane.map_or(n == app.state.session, |p| p == n),
    };
    app.attention.focused && shown
}

impl App {
    /// A message of the attention: a call is a chime in the music while it plays, else the bell
    /// (LOFI-13); the setting goes into the config.
    pub fn attention_msg(&mut self, msg: AttentionMsg) {
        for out in self.attention.update(msg) {
            match out {
                // The music chimes, or tells that the bell rings (LOFI-13).
                AttentionOut::Call => crate::app::music::music_msg(self, crate::core::music::Msg::Call),
                AttentionOut::Save { config, on } => self.out.push(Cmd::SetConfig { config, setting: Setting::Sound(on) }),
            }
        }
    }

    /// The pulse of the button of slot `n`, 0 to 1, while it blinks (ATTN-3).
    pub fn blink(&self, n: usize) -> Option<f32> {
        crate::ui::blink(self, n, self.now)
    }

    /// The turn or the command of slot `n` ended: the bell and the blink, if the user does not see
    /// it (ATTN-1, ATTN-2).
    pub(crate) fn turn_ended(&mut self, n: usize) {
        self.attention_msg(AttentionMsg::Ended { slot: n, seen: sees(self, n), at: self.now.instant });
    }

    /// The end of an answer in the chat of an agent session. An answer that the user stopped, or
    /// one with a question in the queue after it, does not count (ATTN-5).
    pub(crate) fn chat_turn_ended(&mut self, key: &str, stop: &str, queued: bool) {
        let n = (0..SESSIONS).find(|n| session_key(*n) == key);
        if let Some(n) = n.filter(|_| stop != "cancelled" && !queued) {
            self.turn_ended(n);
        }
    }

    /// Each tick: the turns that ended, and the end of the blink of each session that the user
    /// sees (ATTN-4).
    pub(crate) fn attention_tick(&mut self) {
        crate::app::events::agent_msg(self, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::Finished));
        let seen: Vec<usize> = self.attention.blinks().filter(|n| sees(self, *n)).collect();
        if !seen.is_empty() {
            self.attention_msg(AttentionMsg::Seen(seen));
        }
    }

    /// The terminal got or lost the focus (ATTN-11); the music pauses without it (LOFI-15). Back
    /// in write mode, zendo looks at the file at once: a change outside zendo goes into the
    /// loglet (UNDO-15).
    pub(crate) fn on_focus(&mut self, focused: bool) {
        self.attention_msg(AttentionMsg::Focus(focused));
        crate::app::music::music_msg(self, crate::core::music::Msg::Focus(focused));
        if focused && self.docs.writer.mode() == Mode::Write {
            self.reload();
        }
    }
}


