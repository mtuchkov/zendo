//! The modes of the find panel: what it looks for (find-modes.md, FIND-21). The modes are plain
//! values of base; the find panel chooses the next one.
pub use crate::core::shared::find_mode::FindMode;

/// The next mode of `order` after `mode`, round from the last back to the first; or the previous
/// one.
pub(in crate::core::docs) fn step_in(mode: FindMode, back: bool, order: &[FindMode]) -> FindMode {
    let n = order.len();
    let i = order.iter().position(|m| *m == mode).unwrap_or(0);
    order[(i + if back { n - 1 } else { 1 }) % n]
}
