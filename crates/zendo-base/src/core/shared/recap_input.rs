//! What a recap of a file needs from the disk and from git, as the runtime read it: a value of the
//! core, so the components that pass it name no module of IO (CORE-1).

/// The input of a recap of one file (WORK-12).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecapInput {
    /// The path of the file, from the root.
    pub rel: String,
    pub text: String,
    /// The file in git HEAD; none: git does not have it.
    pub head: Option<String>,
    /// The last commit that changed the file.
    pub commit: Option<String>,
    /// The changes of the file against git HEAD, a unified diff; empty: none, or git does not have
    /// the file.
    pub diff: String,
}
