//! The settings of the config that a button or a key of zendo changes (CMD-19).

/// One setting of the config that a button of zendo changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Setting {
    Sound(bool),
    /// `word` is what the status bar says about the change.
    Music {
        on: bool,
        word: String,
    },
    TipsOff,
    /// Add the extensions to `[highlight] declined` (SYNTAX-4).
    Declined(Vec<String>),
    /// The width of the text column, from the width keys (PANES-72).
    Width(u16),
}

impl Setting {
    /// The key of the setting in the config file.
    pub fn key(&self) -> &'static str {
        match self {
            Setting::Sound(_) => "sound",
            Setting::Music { .. } => "music",
            Setting::TipsOff => "tips",
            Setting::Declined(_) => "highlight",
            Setting::Width(_) => "width",
        }
    }
}
