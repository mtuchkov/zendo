//! What a look at the disk changed, which the library of documents tells the root: the root
//! follows the active agent session, the tree, the delta and the find panel from it (FILES-38).

/// What differs from the look before.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Changed {
    /// `project-structure.toml` changed.
    pub structure: bool,
    /// The notes folder or the open document changed.
    pub notes: bool,
    /// The worktree of the active agent session came or went.
    pub worktree: bool,
    /// The active agent session is a different one since the look before: the screen follows it.
    pub follow: bool,
    /// A path that the screen names came or went.
    pub absent: bool,
    /// The head of git moved: a commit, a checkout.
    pub git: bool,
    /// The open document came into being in the checkout of the session: the library reads the
    /// documents again (FILES-44).
    pub came: bool,
}
