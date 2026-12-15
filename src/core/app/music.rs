//! The music component in the app (docs/zendo/lofi.md): the parent gives it its messages and
//! does what it tells (COMP-3, COMP-5).
use super::{App, Cmd, Commands, KeyCode, KeyEvent, Overlay, Pointed, Setting, Target, overlays};
use crate::core::music::{Msg as MusicMsg, Out as MusicOut};
use crate::core::attention as core_attention;
use crate::core::app::{attention as app_attention, info};
use crate::keys::Pane;

/// A message of the music: its out-messages go to the status bar, to the config, and to the stack
/// of the overlays, where its question opens and closes (OVERLAY-1, OVERLAY-3).
pub fn music_msg(app: &mut App, cmds: &mut Commands, msg: MusicMsg) {
    for out in app.music.update(msg) {
        match out {
            MusicOut::Flash(text) => info::flash(app, text),
            // A call that the music does not chime rings the bell (LOFI-13).
            MusicOut::Ring => app_attention::attention_msg(app, cmds, core_attention::Msg::Ring),
            // Only the line of the setting changes in the config (CMD-19).
            MusicOut::Save { config, on, word, how } => {
                // The key that plays the music again comes from the keymap (KEYMAP-11).
                let again = how.then(|| format!("; {}[music] plays it", app.keys.hint(Pane::Global, "music", " or ")));
                let setting = Setting::Music { on, word: word + again.as_deref().unwrap_or_default() };
                cmds.push(Cmd::SetConfig { config, layers: app.cfg.agent_env.sources(), setting });
            }
            MusicOut::QuestionOpened => app.overlays.update(overlays::Msg::Open(Overlay::MusicQuestion)),
            MusicOut::QuestionClosed => app.overlays.update(overlays::Msg::Close(Overlay::MusicQuestion)),
            MusicOut::Ask(ask) => cmds.music.push(Cmd::Music(ask)),
        }
    }
}

/// A key while the question of the first start is open: `yes` or `ok` keeps the music on, `no`
/// or `esc` turns it off (LOFI-12); the other keys do nothing.
pub(super) fn key_music(app: &mut App, cmds: &mut Commands, k: &KeyEvent) {
    use crate::keys::QuestionAct;
    let keep = match app.keys.get::<QuestionAct>(k) {
        Some(QuestionAct::Yes | QuestionAct::Ok) => Some(true),
        Some(QuestionAct::No) => Some(false),
        _ => (k.code == KeyCode::Esc).then_some(false),
    };
    if let Some(keep) = keep {
        music_msg(app, cmds, MusicMsg::Answer(keep));
    }
}

/// A click on an answer of the music question (LOFI-12).
pub(super) fn click_music(app: &mut App, cmds: &mut Commands, p: &Pointed) {
    if let Some(keep) = p.find(|t| if let Target::MusicAnswer(keep) = t { Some(*keep) } else { None }) {
        music_msg(app, cmds, MusicMsg::Answer(keep));
    }
}
