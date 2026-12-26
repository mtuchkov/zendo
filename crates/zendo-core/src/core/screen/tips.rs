//! The tips as a component (COMP-1, COMP-4; docs/zendo/tips.md): the tip menu at start, after
//! the question about the music at the first start, and the tip of the status bar. The parent
//! tells it whether the question about the music waits (COMP-7). It asks the runtime with its own
//! command, which the root wraps in `Cmd::Tips` (COMP-5, COMP-6).
use std::path::PathBuf;

/// The tips of zendo (TIPS-2).
pub const TIPS: &[&str] = &["If a key does not work for you, double-click it to change it."];

/// The tip menu and the tip of the status bar.
#[derive(smart_default::SmartDefault)]
pub struct Tips {
    /// The tip menu waits for the music question (TIPS-1).
    pending: bool,
    /// The tip menu is open.
    open: bool,
    /// `Do not show tips at start` is on (TIPS-4).
    off: bool,
    /// The tip of the status bar, chosen at random at the start (TIPS-8).
    tip: usize,
    /// The config file that the option writes (TIPS-7). `App::new` names it.
    config: PathBuf,
}

/// A message of the tips.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Msg {
    /// The start: the config says whether the user wants the tips (TIPS-1, TIPS-7).
    Start,
    /// The config said whether the user wants the tips.
    Loaded(bool),
    /// Whether the question about the music is open or about to open (TIPS-1).
    MusicWaits(bool),
    /// `[OK]`: the menu closes (TIPS-3).
    Ok,
    /// `Do not show tips at start` on or off (TIPS-5).
    Toggle,
}

/// What the tips ask of the runtime.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// Read the setting `tips` of this config file (TIPS-7); the answer is `Msg::Loaded`.
    Load(PathBuf),
}

/// What the tips tell their parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// What the runtime has to do.
    Ask(Cmd),
    /// Write `tips = false` into this config file (TIPS-4).
    SaveOff(PathBuf),
}

/// What the screen draws of the tips (VIEW-1): the option `Do not show tips at start` of the menu
/// (TIPS-4), and the tip of the status bar (TIPS-8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shown {
    pub off: bool,
    pub status: &'static str,
}

impl Tips {
    pub fn open(&self) -> bool {
        self.open
    }

    /// What the screen draws of the tips: the option of the menu and the tip of the status bar
    /// (VIEW-1, TIPS-4, TIPS-8).
    pub fn view(&self) -> Shown {
        Shown {
            off: self.off,
            status: TIPS[self.tip % TIPS.len()],
        }
    }

    pub fn config(&self) -> &PathBuf {
        &self.config
    }

    /// Choose the tip of the status bar from the nanoseconds of the start (TIPS-8).
    /// The model with the tip that `nanos` of the start picks.
    pub fn picked(self, nanos: u32) -> Self {
        Tips {
            tip: nanos as usize % TIPS.len().max(1),
            ..self
        }
    }

    /// The model that saves its setting in the file `config` (TIPS-7).
    pub fn with_config(self, config: PathBuf) -> Self {
        Tips { config, ..self }
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Start => return vec![Out::Ask(Cmd::Load(self.config.clone()))],
            Msg::Loaded(wanted) => self.pending = wanted,
            // The tip menu opens once the music question has its answer, or has none to wait for.
            Msg::MusicWaits(false) if self.pending => (self.pending, self.open) = (false, true),
            Msg::MusicWaits(_) => {}
            Msg::Toggle => self.off = !self.off,
            Msg::Ok => {
                self.open = false;
                if self.off {
                    return vec![Out::SaveOff(self.config.clone())];
                }
            }
        }
        Vec::new()
    }
}

#[cfg(test)]
#[path = "tips_tests.rs"]
mod tests;
