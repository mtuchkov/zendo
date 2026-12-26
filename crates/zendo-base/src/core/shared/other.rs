//! The other version of the open document that a held key shows in read mode (FILES-45,
//! FILES-47): the library holds the key, the root reads the version and asks for it.
use std::time::Instant;

/// The version that a held key shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Other {
    /// The last commit of `main` (FILES-45).
    Main,
    /// The main checkout on disk (FILES-47).
    Disk,
}

/// What the view of the library gives of a held key (FILES-45 to FILES-47, VIEW-1): the version
/// that the screen draws (`on`), and when the key counts as up (`ends`), which only the wake of the
/// root reads. The record of the library, `library::View`, carries both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PeekView {
    pub on: Option<Other>,
    pub ends: Option<Instant>,
}

impl Other {
    /// The name of the version in the head of the note and in the message when it does not exist.
    pub fn name(self) -> &'static str {
        match self {
            Other::Main => "main",
            Other::Disk => "disk",
        }
    }
}
