//! The music component in the app (docs/zendo/lofi.md): the parent gives it its messages and
//! does what it tells (COMP-3, COMP-5).
use super::*;
use crate::core::music::{Msg as MusicMsg, Out as MusicOut};

impl App {
    /// A message of the music: its out-messages go to the status bar and to the config.
    pub fn music_msg(&mut self, msg: MusicMsg) {
        for out in self.music.update(msg) {
            match out {
                MusicOut::Flash(text) => self.flash(text),
                // Only the line of the setting changes in the config (CMD-19).
                // A call that the music does not chime rings the bell (LOFI-13).
                MusicOut::Ring => {
                    self.attention.update(crate::core::attention::Msg::Rang);
                    self.out.push(Cmd::Ring);
                }
                MusicOut::Save { on, word } => {
                    let setting = Setting::Music { on, word };
                    self.out.push(Cmd::SetConfig { config: self.music.config.clone(), setting });
                }
            }
        }
    }
}

/// A key while the question of the first start is open: `yes` or `ok` keeps the music on, `no`
/// or `esc` turns it off (LOFI-12); the other keys do nothing.
pub(super) fn key_music(app: &mut App, k: &KeyEvent) {
    use crate::keys::QuestionAct;
    let keep = match app.keys.get::<QuestionAct>(k) {
        Some(QuestionAct::Yes | QuestionAct::Ok) => Some(true),
        Some(QuestionAct::No) => Some(false),
        _ => (k.code == KeyCode::Esc).then_some(false),
    };
    if let Some(keep) = keep {
        app.music_msg(crate::core::music::Msg::Answer(keep));
    }
}


