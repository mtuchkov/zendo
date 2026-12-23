//! What the terminals give to read: which terminal shows, and the variables of the agents.
use super::Terminals;
use crate::core::shared;
use std::collections::BTreeMap;

impl Terminals {
    /// The terminals with the programs of the run, when it has its own (a test).
    pub fn with_programs(self, programs: shared::Programs) -> Self {
        Terminals {
            shell: programs.shell,
            home: programs.home,
            ..self
        }
    }

    /// The slot on the full screen, while the session view is open.
    pub fn full_screen(&self) -> Option<usize> {
        self.view
    }

    /// The terminal in the chat pane, in place of the transcript.
    pub fn pane_slot(&self) -> Option<usize> {
        self.pane
    }

    pub fn env(&self) -> &BTreeMap<String, String> {
        &self.env
    }

    pub fn shell_env(&self) -> &BTreeMap<String, String> {
        &self.shell_env
    }
}
