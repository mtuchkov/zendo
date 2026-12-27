//! The questions of `zendo init` about the language servers (docs/zendo/language-server-choice.md):
//! who answers them, and the question in a terminal (LSP-6, LSP-7).

use std::io;
use std::io::{BufRead, Write};

/// Who answers the questions of init.
pub(super) enum Asker<'a, 'b> {
    /// The user in a terminal (LSP-6).
    Terminal(&'a mut Ask<'b>),
    /// No one: init prints the lines of the config (LSP-7).
    NoTerminal,
    /// The profile of the folder is not there, so the file of the choice is not known: init asks
    /// nothing and prints the lines of the config (PROFILE-3, LSP-12).
    NoProfile,
}

/// A question of init in a terminal: the answer, or none at the end of the input (LSP-6).
pub(super) type Ask<'a> = dyn FnMut(&str) -> Option<bool> + 'a;

/// Ask `question` on `out`, and read the answer from `input`: only `y` or `yes` is a yes, and an
/// empty line is a no. The end of the input or an error of the read is no answer (LSP-6).
pub(super) fn ask(input: &mut dyn BufRead, out: &mut dyn Write, question: &str) -> Option<bool> {
    let _ = write!(out, "{question}");
    let _ = out.flush();
    let mut line = String::new();
    match input.read_line(&mut line) {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(matches!(line.trim(), "y" | "Y" | "yes" | "Yes")),
    }
}

/// Ask in the terminal: the question goes to stderr, as the other questions of zendo do.
pub(super) fn ask_in_terminal(question: &str) -> Option<bool> {
    ask(&mut io::stdin().lock(), &mut io::stderr(), question)
}
