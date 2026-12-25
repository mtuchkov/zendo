//! The bases of the delta (WORK-6, WORK-14 to WORK-16) and what the screen shows of the delta pane,
//! plain values that the work chooses and the screen names. No model lives here.

/// What the delta compares the note with (WORK-6, WORK-14).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Base {
    /// The base of the worktree changed view of the checkout of the file: the merge base of
    /// `HEAD` and the branch that the user chose, or the default one (FILES-93, FILES-97).
    #[default]
    Worktree,
    /// The text at the end of your last visit that counted as work.
    LastVisit,
    GitHead,
    /// The last commit of the branch `main`.
    Main,
    /// The last commit of the branch `origin/main`.
    OriginMain,
}

impl Base {
    /// The short name of the base, for the button of the delta (WORK-15).
    pub fn name(self) -> &'static str {
        match self {
            Self::Worktree => "worktree base",
            Self::LastVisit => "last visit",
            Self::GitHead => "HEAD",
            Self::Main => "main",
            Self::OriginMain => "origin/main",
        }
    }
}

/// The state of the delta pane that the screen draws (VIEW-1, WORK-6, WORK-15).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeltaView {
    /// The delta pane is open.
    pub open: bool,
    /// What the delta compares the note with.
    pub base: Base,
    /// The first row of the delta that shows.
    pub scroll: usize,
    /// The visit that runs counts as work (WORK-1).
    pub counts: bool,
    /// The base that `delta.base` switches to: the button names it (WORK-6, WORK-15).
    pub next: Base,
}
