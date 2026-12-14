//! The bases of the delta (WORK-6, WORK-14 to WORK-16).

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
    /// The base that the action `delta.base` switches to (WORK-6).
    pub fn next(self) -> Self {
        match self {
            Self::Worktree => Self::LastVisit,
            Self::LastVisit => Self::GitHead,
            Self::GitHead => Self::Main,
            Self::Main => Self::OriginMain,
            Self::OriginMain => Self::Worktree,
        }
    }

    /// The commit whose text the delta reads: git HEAD also stands in for a last visit that is
    /// not saved yet.
    pub fn commit(self) -> Self {
        if self == Self::LastVisit {
            Self::GitHead
        } else {
            self
        }
    }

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

/// The commit of a text of a base, and the choice of the base of the worktree that it came with
/// (WORK-16).
pub(super) type Of = (Base, u64);
