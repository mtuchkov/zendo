//! What the screen shows of the work (VIEW-1): whether the delta pane is open, its base and its
//! scroll (WORK-6, WORK-15).
use super::{Base, Work};

/// The state of the delta pane that the screen draws.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct View {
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

/// The base that the action `delta.base` switches to (WORK-6).
pub(in crate::core::docs) fn next_base(base: Base) -> Base {
    match base {
        Base::Worktree => Base::LastVisit,
        Base::LastVisit => Base::GitHead,
        Base::GitHead => Base::Main,
        Base::Main => Base::OriginMain,
        Base::OriginMain => Base::Worktree,
    }
}

/// The commit whose text the delta reads for the base `base`: git HEAD also stands in for a last
/// visit that is not saved yet.
pub(in crate::core::docs) fn commit_of(base: Base) -> Base {
    if base == Base::LastVisit {
        Base::GitHead
    } else {
        base
    }
}

impl Work {
    /// What the screen shows of the delta pane.
    pub fn view(&self) -> View {
        View {
            open: self.delta_open,
            base: self.delta_base,
            scroll: self.delta_scroll,
            counts: self.visit_counts(),
            next: next_base(self.delta_base),
        }
    }
}
