//! What zendo says when it ends by a panic (ADR 0044): the message for the user (FAIL-10) and the
//! report for the file of the reports (FAIL-11). Both are texts only: the hook of the panic
//! writes them.
use std::io;
use std::path::Path;

/// A panic of zendo, as the report and the message tell it.
pub(super) struct Crash {
    /// What the panic said.
    pub text: String,
    /// The place in the code: the file, the line and the column.
    pub place: String,
    /// The name of the thread that panicked.
    pub thread: String,
    /// The trace of the stack.
    pub trace: String,
}

/// The version of zendo that the report names.
const VERSION: &str = env!("CARGO_PKG_VERSION");

impl Crash {
    /// The report of the panic at the time `at`, for the file of the reports (FAIL-11).
    pub(super) fn report(&self, at: &str) -> String {
        let (said, trace) = (self.said("panic: ", "\nplace: ", "\nthread: "), &self.trace);
        format!("--- zendo {VERSION}, {at}\n{said}\ntrace:\n{trace}\n\n")
    }

    /// The text of the panic, then `at` and its place, then `on` and its thread.
    fn said(&self, panic: &str, at: &str, on: &str) -> String {
        let (text, place, thread) = (&self.text, &self.place, &self.thread);
        format!("{panic}{text}{at}{place}{on}{thread}")
    }

    /// The message for the user (FAIL-10); `editor`: the program held the terminal, so a document
    /// can have text that is not saved; `kept` is the file of the report, or why the report is not
    /// in it (FAIL-12). `None`: this program keeps no report.
    pub(super) fn message(&self, editor: bool, kept: Option<(&Path, io::Result<()>)>) -> String {
        let said = self.said("", "\n  at ", ", on the thread ");
        let report = match kept {
            Some((file, Ok(()))) => format!("\nThe report is in {}.", file.display()),
            Some((file, Err(error))) => format!(
                "\nzendo could not write the report to {}: {error}.",
                file.display()
            ),
            None => String::new(),
        };
        let lost = match editor {
            true => " The text since the last save is lost.",
            false => "",
        };
        format!(
            "zendo stopped because of a defect in zendo (a panic): {said}\n\
             The files that zendo saved are not changed.{lost}\n\
             If a write ran at that moment, its backup `name~~` is beside the file, and the next start asks which version stays.{report}"
        )
    }
}

#[cfg(test)]
#[path = "terminal_crash_tests.rs"]
mod tests;
