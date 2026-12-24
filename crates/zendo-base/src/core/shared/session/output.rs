//! The result of the last command of a terminal (docs/zendo/terminal/terminal-output.md, TERM-23).

/// The result of a command (TERM-23, TERM-33).
#[derive(Clone, Debug, PartialEq)]
pub struct Output {
    pub command: String,
    /// `None`: the shell sends no marks, so the exit code is unknown (TERM-27).
    pub exit: Option<i32>,
    /// The output without ANSI codes: the last lines of it, as many as the recorder keeps (TERM-32).
    pub text: String,
    /// The lines that the result dropped from the start (TERM-32).
    pub dropped: usize,
    /// False while the command runs (TERM-30).
    pub done: bool,
}
