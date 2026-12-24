//! The chat tools under the chat input (docs/zendo/chat-tools.md): the cursor on them and the
//! choice of the open document. The composer holds them, and its window gives them their messages;
//! the parent tells how many tools show and which document is open.

/// The cursor on the chat tools and the open document that the user selected.
#[derive(Clone, Debug, Default)]
pub struct Tools {
    /// The tool with the cursor; None while the cursor is in the chat input (TOOLS-6, TOOLS-8).
    cursor: Option<usize>,
    /// The open document that goes with the question; none goes by default (TOOLS-2, TOOLS-5).
    doc: Option<String>,
}

/// A message of the chat tools.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Msg {
    /// `down` on the last row of the input: the cursor goes to the first tool (TOOLS-6).
    Enter,
    /// The cursor goes back into the chat input (TOOLS-8, TOOLS-11).
    Leave,
    /// Move the cursor by `by` tools of `count`; above the top tool it goes back into the input
    /// when `out` is true (TOOLS-7, TOOLS-8).
    Step { by: isize, count: usize, out: bool },
    /// The user turns the tool `open document` of the document `id` on or off (TOOLS-4).
    ToggleDoc { id: String },
    /// The open document is `id` now, or none is open: another document starts off, and so does
    /// the next one after none (TOOLS-2, TOOLS-5).
    SyncDoc { id: Option<String> },
    /// The file or folder `old` has the name `new` now: the choice of a document in it follows it
    /// (TOOLS-5).
    Moved { old: String, new: String },
}

impl Tools {
    /// The tool with the cursor, while the cursor is on the tools.
    pub fn cursor(&self) -> Option<usize> {
        self.cursor
    }

    /// The open document `id` goes with the question (TOOLS-3).
    pub fn doc_selected(&self, id: &str) -> bool {
        self.doc.as_deref() == Some(id)
    }

    pub fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Enter => self.cursor = Some(0),
            Msg::Leave => self.cursor = None,
            Msg::Step { by, count, out } => {
                self.cursor = self.cursor.and_then(|at| step(at, by, count, out))
            }
            Msg::ToggleDoc { id } => self.doc = (!self.doc_selected(&id)).then_some(id),
            Msg::SyncDoc { id } if self.doc != id => self.doc = None,
            Msg::SyncDoc { .. } => {}
            Msg::Moved { old, new } => self.doc = self.doc.take().map(|d| renamed(&d, &old, &new)),
        }
    }
}

/// The id `id` after the file or folder `old` got the name `new`: a document in a folder that moved
/// moves with it.
fn renamed(id: &str, old: &str, new: &str) -> String {
    match id.strip_prefix(old) {
        Some("") => new.to_string(),
        Some(rest) if rest.starts_with('/') => format!("{new}{rest}"),
        _ => id.to_string(),
    }
}

/// The tool `by` steps from `at`, kept among the `count` tools; None above the top one when `out`.
fn step(at: usize, by: isize, count: usize, out: bool) -> Option<usize> {
    let to = at as isize + by;
    if to < 0 && out {
        return None;
    }
    Some(to.clamp(0, count.saturating_sub(1) as isize) as usize)
}

#[cfg(test)]
#[path = "tools_tests.rs"]
mod tests;
