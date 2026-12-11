//! The music component in the app (docs/zendo/lofi.md): the parent gives it its messages and
//! does what it tells (COMP-3, COMP-5).
use super::*;
use crate::core::music::{Msg as MusicMsg, Out as MusicOut};

/// A message of the music: its out-messages go to the status bar and to the config.
pub fn music_msg(app: &mut App, cmds: &mut Commands, msg: MusicMsg) {
    for out in app.music.update(msg) {
        match out {
            MusicOut::Flash(text) => crate::core::app::info::flash(app, text),
            // Only the line of the setting changes in the config (CMD-19).
            // A call that the music does not chime rings the bell (LOFI-13).
            MusicOut::Ring => {
                app.attention.update(crate::core::attention::Msg::Rang);
                cmds.push(Cmd::Ring);
            }
            MusicOut::Save { on, word, how } => {
                // The key that plays the music again comes from the keymap (KEYMAP-11).
                let again = how.then(|| format!("; {}[music] plays it", app.keys.hint(crate::keys::Pane::Global, "music", " or ")));
                let setting = Setting::Music { on, word: word + again.as_deref().unwrap_or_default() };
                cmds.push(Cmd::SetConfig { config: app.music.config.clone(), profile: app.cfg.agent_env.profile.clone(), setting });
            }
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
        music_msg(app, cmds, crate::core::music::Msg::Answer(keep));
    }
}



/// A click on an answer of the question of the first start (LOFI-12).
pub(super) fn click_music(app: &mut App, cmds: &mut Commands, p: &Pointed) {
    if let Some(keep) = p.find(|t| if let Target::MusicAnswer(keep) = t { Some(*keep) } else { None }) {
        music_msg(app, cmds, crate::core::music::Msg::Answer(keep));
    }
}
