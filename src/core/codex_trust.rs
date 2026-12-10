//! The question of the trust of the hooks of zendo in Codex (CODEXCLI-6 to CODEXCLI-8): the start
//! of Codex that waits for the answer, and what the core asks the runtime about the Codex config.
use std::path::PathBuf;

/// A start of Codex that waits: the slot of its terminal, and its first prompt (HANDOFF-5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Start {
    pub n: usize,
    pub prompt: Option<String>,
}

/// What the core asks the runtime about the Codex config at `config`.
#[derive(Clone, Debug)]
pub enum Ask {
    /// Does it trust the hooks of zendo?
    Check { config: PathBuf, start: Start },
    /// Record the trust of the hooks of zendo in it (CODEXCLI-7).
    Record { config: PathBuf, start: Start },
}

/// The answer of the runtime.
#[derive(Clone, Debug)]
pub enum Told {
    Checked { trusted: bool, start: Start },
    /// The record is done, or the error that stopped it; the config is then as it was.
    Recorded { error: Option<String>, start: Start },
}

/// The answers of the popup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// zendo records the trust.
    Trust,
    /// Codex shows its own review of the hooks in the `F5` terminal (CODEXCLI-8).
    InCodex,
    NotNow,
}

/// The Codex config of the user, and the start of Codex that waits for the popup.
#[derive(Clone, Debug, Default)]
pub struct CodexTrust {
    /// None: zendo does not look at the trust, as in a test that reads no file of the home.
    config: Option<PathBuf>,
    asking: Option<Start>,
}

impl CodexTrust {
    pub fn of(config: Option<PathBuf>) -> Self {
        CodexTrust { config, asking: None }
    }

    pub fn config(&self) -> Option<&PathBuf> {
        self.config.as_ref()
    }

    /// The popup shows.
    pub fn asking(&self) -> bool {
        self.asking.is_some()
    }

    pub fn ask(&mut self, start: Start) {
        self.asking = Some(start);
    }

    /// The popup closes with the start that waited.
    pub fn answer(&mut self) -> Option<Start> {
        self.asking.take()
    }
}
