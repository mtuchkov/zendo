//! The copies to the clipboard of the system as a component (COMP-1, COMP-4; PANES-13): the root
//! gives it the last text that a step copied, the component asks the runtime for the copy, and a
//! copy that no tool of the system takes shows once in a run, as no success comes to end it
//! (COMMAND-8, FAIL-1). The terminal got the text already: the loop wrote its OSC 52 sequence.

/// The copies: whether a failure showed in this run.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Copies {
    failed: bool,
}

/// A message of the copies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// The last text that a step copied (PANES-13).
    Copy(String),
    /// No tool of the clipboard of the system took a copy: the copy went only to the clipboard of
    /// the terminal; `tools` are the tools that zendo tried (COMMAND-8, FAIL-6).
    Failed { tools: Vec<String> },
}

/// A command of the copies for the runtime (COMP-6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Cmd {
    /// Give the text to the first tool of the clipboard of the system that takes it; only a
    /// failure answers (COMMAND-8).
    Copy(String),
}

/// What the copies tell their parent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// A command for the runtime (COMP-6).
    Do(Cmd),
    /// Words for the status bar, after the words that show, so that a failure hides none (FAIL-1,
    /// COMMAND-8).
    Tell(String),
}

/// What the screen can show of the copies (VIEW-1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shown {
    /// A copy went only to the terminal in this run.
    pub failed: bool,
}

impl Copies {
    /// Take the message `msg` of the parent.
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Copy(text) => vec![Out::Do(Cmd::Copy(text))],
            Msg::Failed { tools } if !self.failed => {
                self.failed = true;
                let text = format!(
                    "the copy went only to the terminal: no clipboard tool took it; install one of {}",
                    tools.join(", ")
                );
                vec![Out::Tell(text)]
            }
            Msg::Failed { .. } => Vec::new(),
        }
    }

    /// What the screen can show of the copies (VIEW-1). Nothing reads it yet: the user decided on
    /// 2026-12-15 that this state gets a journal view later (#355).
    pub fn view(&self) -> Shown {
        Shown {
            failed: self.failed,
        }
    }
}

#[cfg(test)]
#[path = "copies_tests.rs"]
mod tests;
