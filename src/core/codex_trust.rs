//! The questions of the machine in popups: the trust of the hooks of zendo in Codex (CODEXCLI-6 to
//! CODEXCLI-8), and, after the upgrade of the top bar, the font recipe (CMD-31). Each answer is kept
//! with the state that it was about, and a question comes again only when the state differs
//! (CMD-32).
use std::path::PathBuf;

/// A start of Codex that waits: the slot of its terminal, and its first prompt (HANDOFF-5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Start {
    pub n: usize,
    pub prompt: Option<String>,
}

/// What the core asks the runtime about the machine.
#[derive(Clone, Debug)]
pub enum Ask {
    /// Does the Codex config trust the hooks of zendo, and did the user say no for its state? With
    /// `needs_home`, as after an upgrade, a machine without a Codex home has no question (CMD-31).
    Check { config: PathBuf, answers: Option<PathBuf>, needs_home: bool },
    /// Record the trust of the hooks of zendo in the Codex config (CODEXCLI-7); a record that fails
    /// leaves a mark in the file `answers`, so that the next start asks again (CMD-33).
    Record { config: PathBuf, answers: Option<PathBuf> },
    /// The user answered `question` about `state`: keep a `no` (CMD-32), and drop the mark `mark`
    /// of the question in the file `answers` (CMD-33).
    Answered { answers: PathBuf, question: &'static str, state: String, no: bool, mark: String },
    /// Does the font recipe of `terminal` in `recipes` work, and did the user say no for it?
    Recipe { answers: Option<PathBuf>, recipes: PathBuf, terminal: String },
}

/// The answer of the runtime.
#[derive(Clone, Debug)]
pub enum Told {
    Checked { trusted: bool, state: String, said_no: bool },
    /// No Codex home: no question about Codex (CMD-31).
    NoCodex,
    /// The record is done, or the error that stopped it; the config is then as it was.
    Recorded { error: Option<String> },
    Recipe { works: bool, state: String, said_no: bool, terminal: String },
}

/// The answers of the popup of the trust.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// zendo records the trust.
    Trust,
    /// Codex shows its own review of the hooks in the `F5` terminal (CODEXCLI-8).
    InCodex,
    No,
}

/// The files of the machine that the questions are about, the starts of Codex that wait, and the
/// popups that show.
#[derive(Clone, Debug, Default)]
pub struct CodexTrust {
    /// None: zendo does not look at the trust, as in a test that reads no file of the home.
    config: Option<PathBuf>,
    /// The file of the answers; none: zendo keeps no answer.
    pub answers: Option<PathBuf>,
    /// The program `zendo`, for `zendo setup fonts` in the `F5` terminal.
    pub zendo: PathBuf,
    /// A check or a record of the trust runs: no second one starts.
    busy: bool,
    /// The popup of the trust shows, about this state.
    asking: Option<String>,
    /// The starts of Codex that wait for the trust: each starts after the answer.
    waiting: Vec<Start>,
    /// The popup of the font recipe shows, about this state and terminal.
    recipe: Option<(String, String)>,
}

impl CodexTrust {
    pub fn of(config: Option<PathBuf>, answers: Option<PathBuf>, zendo: PathBuf) -> Self {
        CodexTrust { config, answers, zendo, ..Default::default() }
    }

    pub fn config(&self) -> Option<&PathBuf> {
        self.config.as_ref()
    }

    /// A check or a record runs, or the popup asks: what comes now waits.
    pub fn pending(&self) -> bool {
        self.busy || self.asking.is_some()
    }

    pub fn set_busy(&mut self, busy: bool) {
        self.busy = busy;
    }

    pub fn wait(&mut self, start: Start) {
        self.waiting.push(start);
    }

    /// The starts that waited, in their order.
    pub fn take_waiting(&mut self) -> Vec<Start> {
        std::mem::take(&mut self.waiting)
    }

    /// The popup of the trust shows.
    pub fn asking(&self) -> bool {
        self.asking.is_some()
    }

    pub fn ask(&mut self, state: String) {
        self.asking = Some(state);
    }

    /// The popup of the trust closes with the state that it asked about.
    pub fn answer(&mut self) -> Option<String> {
        self.asking.take()
    }

    /// The popup of the font recipe shows.
    pub fn asking_recipe(&self) -> bool {
        self.recipe.is_some()
    }

    pub fn ask_recipe(&mut self, state: String, terminal: String) {
        self.recipe = Some((state, terminal));
    }

    /// The popup of the font recipe closes with its state and its terminal.
    pub fn answer_recipe(&mut self) -> Option<(String, String)> {
        self.recipe.take()
    }
}
