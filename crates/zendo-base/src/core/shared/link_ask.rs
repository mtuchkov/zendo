//! The plain data of the search of a link that the root and the screen name (LINK-5, LINK-8): what
//! a key does where no target of a link is found, and the line of a code file as the highlight of
//! the runtime keeps it. The search of the docs group decides; no model lives here.

/// What goes on where no target of a link is found: `enter` does what it did before (LINK-8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoLink {
    Nothing,
    /// `enter` in read mode starts write mode.
    Write,
    /// `enter` in the transcript goes back to the input.
    Input,
    /// A ctrl-click in a code file: the server of its language finds the definition of the name
    /// at this line and char, from 0 (NAV-1, NAV-5).
    Code {
        line: usize,
        column: usize,
    },
}

/// The line of the texts of an ask in a code file, as the runtime keeps the highlight of its run:
/// the language of the run and whether every language is on, the line in the run, from 0, and the
/// hash of each chunk of the run up to the one of the line (LINK-5).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CodeLine {
    pub lang: String,
    pub every: bool,
    pub line: usize,
    pub hashes: Vec<u64>,
}
