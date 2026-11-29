//! What the core asks the runtime to do (chapter 3 of the zendo book): each effect on the outer
//! world is a command, a value that `update` returns (COMMAND-1, COMMAND-3, COMMAND-4).
use super::*;
use crate::keys::Key;
use crate::setup::config::UserConfig;

/// The effects of zendo on the outer world. Each stage of the move to the core and the runtime
/// (docs/milestones/tea-architecture.md) adds the commands of one kind of IO.
#[derive(Debug)]
pub enum Cmd {
    /// Write the text of a file of zendo itself in `.zendo`.
    Write { file: Own, text: String },
    /// Change one setting in the config file of the user; only its line changes (CMD-19).
    SetConfig { config: PathBuf, setting: Setting },
    /// Write the keys of one action, and read the keymap again (REKEY-2).
    WriteKeys { config: PathBuf, target: rekey::KeyTarget, keys: Vec<Key>, word: String },
}

/// A file of zendo itself in `.zendo`, whole in one write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Own {
    /// `db.json`: the saved state.
    State,
    /// `db.log.json`: the undo loglets of the documents (UNDO-4).
    Logs,
}

/// One setting of the config that a button of zendo changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Setting {
    Sound(bool),
    /// `word` is what the status bar says about the change.
    Music { on: bool, word: String },
    TipsOff,
}

impl Setting {
    pub fn apply(&self, user: &mut UserConfig) {
        match self {
            Setting::Sound(on) => user.sound = Some(*on),
            Setting::Music { on, .. } => user.music = Some(*on),
            Setting::TipsOff => user.tips = Some(false),
        }
    }
}

impl Cmd {
    /// Whether the order of this command among the commands of its kind counts: two writes of
    /// one file end in the order in which the core asked for them.
    pub fn in_order(&self) -> bool {
        match self {
            Cmd::Write { .. } | Cmd::SetConfig { .. } | Cmd::WriteKeys { .. } => true,
        }
    }
}

impl App {
    /// The saved state changed: the runtime writes it.
    pub(crate) fn save_state(&mut self) {
        self.out.push(Cmd::Write { file: Own::State, text: self.state.text() });
    }
}
