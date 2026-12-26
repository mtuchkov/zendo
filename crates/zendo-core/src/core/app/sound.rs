//! The sound group in the app (docs/zendo/attention.md, docs/zendo/lofi.md): the root gives it its
//! messages and does what it tells (COMP-3, COMP-5); the group decides the call between the
//! attention and the music itself (COMP-8).
use super::{
    App, Cmd, Commands, KeyCode, KeyEvent, Overlay, Pointed, SafeCmd, Setting, Target, info,
    overlays,
};
use crate::core::app::shown;
use crate::core::media::{Msg as SoundMsg, Out as SoundOut};
use crate::keys::Pane;

/// A message of the sound group: its out-messages go to the runtime, to the status bar, to the
/// config, and to the stack of the overlays, where the question of the music opens and closes
/// (OVERLAY-1, OVERLAY-3).
pub fn sound_msg(app: &mut App, cmds: &mut Commands, msg: SoundMsg) {
    for out in shown::sound(app, msg) {
        match out {
            // The loop of the program rings the bell (ATTN-12).
            SoundOut::Safe(ask) => cmds.push(Cmd::Safe(SafeCmd::Sound(ask))),
            SoundOut::Ask(ask) => cmds.music.push(Cmd::Sound(ask)),
            SoundOut::SaveSound { config, on } => cmds.push(Cmd::SetConfig {
                config,
                layers: app.cfg.agent_env.sources(),
                setting: Setting::Sound(on),
            }),
            // Only the line of the setting changes in the config (CMD-19).
            SoundOut::SaveMusic {
                config,
                on,
                word,
                how,
            } => {
                // The key that plays the music again comes from the keymap (KEYMAP-11).
                let again = how.then(|| {
                    format!(
                        "; {}[music] plays it",
                        app.keys.hint(Pane::Global, "music", " or ")
                    )
                });
                let setting = Setting::Music {
                    on,
                    word: word + again.as_deref().unwrap_or_default(),
                };
                cmds.push(Cmd::SetConfig {
                    config,
                    layers: app.cfg.agent_env.sources(),
                    setting,
                });
            }
            SoundOut::Flash(text) => info::flash(app, text),
            // `shown::sound` keeps it already; the copy takes it again, as it is (D-R1-2).
            SoundOut::Shown(shown) => app.shown.sound = shown,
            SoundOut::QuestionOpened => app
                .overlays
                .update(overlays::Msg::Open(Overlay::MusicQuestion)),
            SoundOut::QuestionClosed => app
                .overlays
                .update(overlays::Msg::Close(Overlay::MusicQuestion)),
            // The next look gives the sound group what the screen shows (ATTN-4).
            SoundOut::LookAgain => app.looked = None,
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
        sound_msg(app, cmds, SoundMsg::answer(keep));
    }
}

/// A click on an answer of the music question (LOFI-12).
pub(super) fn click_music(app: &mut App, cmds: &mut Commands, p: &Pointed) {
    if let Some(keep) = p.find(|t| {
        if let Target::MusicAnswer(keep) = t {
            Some(*keep)
        } else {
            None
        }
    }) {
        sound_msg(app, cmds, SoundMsg::answer(keep));
    }
}
