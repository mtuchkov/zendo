//! What the terminals give to read: which terminal shows, the pressed button, the quit, the
//! variables of the agents.
use super::Terminals;
use crate::core::shared::session::Command;
use std::time::Instant;
use crate::core::shared;
use std::collections::BTreeMap;

impl Terminals {
    /// The terminals with the programs of the run, when it has its own (a test).
    pub fn with_programs(self, programs: shared::Programs) -> Self {
        Terminals { command: programs.handoff, shell: programs.shell, home: programs.home, ..self }
    }

    /// The program of the Claude Code sessions of the run, when it is not the one of the profile.
    pub fn command(&self) -> Option<&Command> {
        self.command.as_ref()
    }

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

    pub fn env(&self) -> &BTreeMap<String, String> {
        &self.env
    }

    pub fn shell_env(&self) -> &BTreeMap<String, String> {
        &self.shell_env
    }
}
