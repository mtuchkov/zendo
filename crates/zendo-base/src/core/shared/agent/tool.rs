//! The state of a tool call of the agent and what it tells (ACT-1, ACT-6, ACT-8, INTER-2).

/// The state of a tool call (ACT-1, ACT-8).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToolState {
    #[default]
    Pending,
    Running,
    Done,
    Failed,
}

impl ToolState {
    /// The call ended, well or not.
    pub fn ended(self) -> bool {
        matches!(self, ToolState::Done | ToolState::Failed)
    }
}

/// What a tool call tells besides its state: its first file and line, the first line of its
/// error, its input, its output, and the exit code of a command (ACT-6, ACT-8, INTER-2).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ToolInfo {
    pub place: Option<String>,
    pub line: Option<u32>,
    pub error: Option<String>,
    pub input: Option<String>,
    /// The lines of the output or of the diff; an update without output leaves it empty.
    pub output: Vec<String>,
    pub exit: Option<i32>,
}

impl ToolInfo {
    /// Take what an update tells; what it leaves out stays.
    pub fn merge(&mut self, new: ToolInfo) {
        self.place = new.place.or(self.place.take());
        self.line = new.line.or(self.line);
        self.error = new.error.or(self.error.take());
        self.input = new.input.or(self.input.take());
        self.exit = new.exit.or(self.exit);
        if !new.output.is_empty() {
            self.output = new.output;
        }
    }
}

#[cfg(test)]
#[path = "tool_tests.rs"]
mod tests;
