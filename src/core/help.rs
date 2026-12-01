//! The help of the keys as a component (COMP-1, COMP-4): the pane that it shows, the keymap file
//! of the config, and what is wrong in the keymap (PANES-30, PANES-31). Whether it is open, the
//! stack of the overlays holds (OVERLAY-1).
use crate::keys::Pane;

#[derive(Default)]
pub struct KeyHelp {
    /// The pane whose keys the help shows.
    pane: Pane,
    /// What is wrong in `[keys]` of the config.
    problems: Vec<String>,
    /// The keymap file that the config names (PANES-31).
    file: Option<String>,
}

/// A message of the help.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// Show the keys of this pane (PANES-30).
    Show(Pane),
    /// The keymap changed: its problems and its file (PANES-31).
    Keymap { problems: Vec<String>, file: Option<String> },
}

impl KeyHelp {
    pub fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Show(pane) => self.pane = pane,
            Msg::Keymap { problems, file } => (self.problems, self.file) = (problems, file),
        }
    }

    pub fn new(problems: Vec<String>, file: Option<String>) -> Self {
        Self { pane: Pane::default(), problems, file }
    }

    pub fn pane(&self) -> Pane {
        self.pane
    }

    pub fn problems(&self) -> &[String] {
        &self.problems
    }

    pub fn file(&self) -> Option<&String> {
        self.file.as_ref()
    }
}

#[cfg(test)]
#[path = "help_tests.rs"]
mod tests;
