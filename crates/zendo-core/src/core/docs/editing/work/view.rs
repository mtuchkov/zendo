//! What the screen shows of the work (VIEW-1): whether the delta pane is open, its base and its
//! scroll (WORK-6, WORK-15), as the plain view of base; the choice of the next base stays here.
use super::{Base, View, Work};
use crate::core::shared::ink;
use crate::core::shared::theme::Theme;
use ratatui::text::Line;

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

    /// The rows of the recap `text` at `width` in the colors of the theme `t`, for the head of a
    /// note (VIEW-4, S81-121); no lines while the model has not laid them.
    pub fn recap_lines(&self, text: &str, width: usize, t: &Theme) -> Vec<Line<'static>> {
        ink::lines(self.recap_rows(text, width).unwrap_or_default(), t)
    }
}
