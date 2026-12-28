//! The settings of the config that a button of zendo changes (CMD-19), and those that the answer
//! of the question at the quit keeps (KEEP-3, KEEP-4).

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
    /// The width of the text column, as the run has it (KEEP-3, KEEP-4).
    Width(u16),
    /// The width of the code column, as the run has it (KEEP-10).
    CodeWidth(u16),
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
            Setting::CodeWidth(_) => "code_width",
        }
    }
}

/// The level where the answer of the question at the quit keeps the settings of the run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    /// `.zendo/overrides.toml` of the main checkout (KEEP-3).
    Project,
    /// The file that REPO-3 names, without `.zendo/overrides.toml` (KEEP-4).
    Profile,
}

/// What the answer of the question at the quit keeps: the marked settings at a level, none for the
/// answer nowhere, and whether the question comes no more (KEEP-3 to KEEP-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Keep {
    pub level: Option<Level>,
    pub settings: Vec<Setting>,
    /// Write `ask_to_keep_settings = false` into the config (KEEP-6).
    pub never_ask: bool,
}
