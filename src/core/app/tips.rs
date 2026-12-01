//! The tips component in the app (docs/zendo/tips.md): the parent gives it its messages, tells it
//! whether the music question waits, and does what it tells (COMP-3, COMP-7).
use super::*;
pub use crate::core::tips::{TIPS, Tips};
use crate::core::tips::{Msg as TipsMsg, Out as TipsOut};

impl App {
    /// A message of the tips: its out-messages become commands.
    pub fn tips_msg(&mut self, msg: TipsMsg) {
        for out in self.tips.update(msg) {
            self.out.push(match out {
                TipsOut::Load(config) => Cmd::LoadTips { config },
                TipsOut::SaveOff(config) => Cmd::SetConfig { config, setting: Setting::TipsOff },
            });
        }
        // The tip menu comes after the music question (TIPS-1).
        self.tips.update(TipsMsg::MusicWaits(music_waits(self)));
    }
}

/// The question about the music is open, or opens as soon as the output plays (TIPS-1).
pub(super) fn music_waits(app: &App) -> bool {
    app.music.asking || (app.music.ask_pending && app.music.state() != crate::music::State::Unavailable)
}

/// A key while the tip menu is open: `ok` closes it, `toggle` turns the option on or off, other
/// keys do nothing (TIPS-3, TIPS-5).
pub(super) fn key_tips(app: &mut App, k: &KeyEvent) {
    use crate::keys::QuestionAct;
    match app.keys.get::<QuestionAct>(k) {
        Some(QuestionAct::Ok) => app.tips_msg(TipsMsg::Ok),
        Some(QuestionAct::Toggle) => app.tips_msg(TipsMsg::Toggle),
        _ => {}
    }
}

/// A click while the tip menu is open: on the option or on `[OK]`; other clicks do nothing.
pub(super) fn click_tips(app: &mut App, p: &Pointed) {
    match p.find(|t| if let Target::Tip(ok) = t { Some(*ok) } else { None }) {
        Some(false) => app.tips_msg(TipsMsg::Toggle),
        Some(true) => app.tips_msg(TipsMsg::Ok),
        None => {}
    }
}


