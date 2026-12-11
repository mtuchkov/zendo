//! The settings of the config that a button of zendo changes (CMD-19).
use crate::setup::config::UserConfig;

/// One setting of the config that a button of zendo changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Setting {
    Sound(bool),
    /// `word` is what the status bar says about the change.
    Music { on: bool, word: String },
    TipsOff,
    /// Add the extensions to `[highlight] declined` (SYNTAX-4).
    Declined(Vec<String>),
}

impl Setting {
    pub fn apply(&self, user: &mut UserConfig) {
        match self {
            Setting::Sound(on) => user.sound = Some(*on),
            Setting::Music { on, .. } => user.music = Some(*on),
            Setting::TipsOff => user.tips = Some(false),
            Setting::Declined(exts) => user.highlight.get_or_insert_default().decline(exts),
        }
    }

    /// The setting as it goes into its file, over the settings of the run that `run` reads: a list
    /// goes into a file as a whole, so a decline keeps the extensions that the run declines
    /// already, also those that another file declines (SYNTAX-4, REPO-3).
    pub fn over_run(&self, run: impl FnOnce() -> UserConfig) -> Setting {
        match self {
            Setting::Declined(exts) => {
                let mut all = run().highlight.and_then(|h| h.declined).unwrap_or_default();
                all.extend(exts.iter().cloned());
                Setting::Declined(all)
            }
            other => other.clone(),
        }
    }

    /// The key of the setting in the config file.
    pub fn key(&self) -> &'static str {
        match self {
            Setting::Sound(_) => "sound",
            Setting::Music { .. } => "music",
            Setting::TipsOff => "tips",
            Setting::Declined(_) => "highlight",
        }
    }
}
