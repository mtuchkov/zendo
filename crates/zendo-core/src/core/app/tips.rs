//! The tips component in the app (docs/zendo/tips.md): the parent gives it its messages, tells it
//! whether the music question waits, and does what it tells (COMP-3, COMP-7).
use super::{App, Cmd, Commands, KeyEvent, Overlay, Pointed, Setting, Target};
use crate::core::screen::tips::{Msg as TipsMsg, Out as TipsOut};
pub use crate::core::screen::tips::{TIPS, Tips};

/// A message of the tips: its out-messages become commands.
pub(in crate::core) fn tips_msg(app: &mut App, cmds: &mut Commands, msg: TipsMsg) {
    for out in app.tips.update(msg) {
        cmds.push(match out {
            TipsOut::Ask(ask) => Cmd::Tips {
                ask,
                layers: app.cfg.agent_env.sources(),
            },
            TipsOut::SaveOff(config) => Cmd::SetConfig {
                config,
                layers: app.cfg.agent_env.sources(),
                setting: Setting::TipsOff,
            },
        });
    }
    // The tip menu comes after the music question (TIPS-1).
    app.tips.update(TipsMsg::MusicWaits(music_waits(app)));
}

/// The question about the music is open (TIPS-1): the music opens it in the stack of the overlays
/// as soon as its output plays.
pub(super) fn music_waits(app: &App) -> bool {
    app.overlays.has(Overlay::MusicQuestion)
}

/// A key while the tip menu is open: `ok` closes it, `toggle` turns the option on or off, other
/// keys do nothing (TIPS-3, TIPS-5).
pub(super) fn key_tips(app: &mut App, cmds: &mut Commands, k: &KeyEvent) {
    use crate::keys::TipAct;
    match app.keys.get::<TipAct>(k) {
        Some(TipAct::Ok) => tips_msg(app, cmds, TipsMsg::Ok),
        Some(TipAct::Toggle) => tips_msg(app, cmds, TipsMsg::Toggle),
        _ => {}
    }
}

/// A click while the tip menu is open: on the option or on `[OK]`; other clicks do nothing.
pub(super) fn click_tips(app: &mut App, cmds: &mut Commands, p: &Pointed) {
    match p.find(|t| {
        if let Target::Tip(ok) = t {
            Some(*ok)
        } else {
            None
        }
    }) {
        Some(false) => tips_msg(app, cmds, TipsMsg::Toggle),
        Some(true) => tips_msg(app, cmds, TipsMsg::Ok),
        None => {}
    }
}
