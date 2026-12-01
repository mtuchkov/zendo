//! What the terminals give to read: which terminal shows, the pressed button, the quit, the
//! variables of the agents.
use super::Terminals;
use std::time::Instant;

impl Terminals {
    pub fn view(&self) -> Option<usize> {
        self.view
    }

    pub fn pane(&self) -> Option<usize> {
        self.pane
    }

    pub fn pressed(&self) -> Option<(usize, (u16, u16, u16, u16))> {
        self.pressed
    }

    pub fn quit_asked(&self) -> Option<Instant> {
        self.quit_asked
    }

    pub fn env(&self) -> &std::collections::BTreeMap<String, String> {
        &self.env
    }

    pub fn shell_env(&self) -> &std::collections::BTreeMap<String, String> {
        &self.shell_env
    }
}
