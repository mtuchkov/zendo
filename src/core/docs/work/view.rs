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
}

impl Work {
    /// What the screen shows of the delta pane.
    pub fn view(&self) -> View {
        View {
            open: self.delta_open,
            base: self.delta_base,
            scroll: self.delta_scroll,
            counts: self.visit_counts(),
        }
    }
}
