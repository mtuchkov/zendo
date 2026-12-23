//! Write mode: up and down by the rows on the screen, as the spans of the source of the rows of the
//! editor show them (`core::shared::row_span`).
use super::{App, Commands, Pass};
use crate::core::app::{files_apply, fit};
use crate::core::docs;
use crate::core::shared::row_span::cursor_span;

/// Up or down by rows on the screen, as write mode shows them; the editor's own rows when the
/// screen has none yet.
pub(crate) fn write_vertical(app: &mut App, cmds: &mut Commands, delta: isize) {
    use crate::core::docs::editor::Msg as Edit;
    let plan = fit::written(app, Pass::Front);
    let (spans, width) = (&plan.rows.spans, usize::from(plan.col.width));
    let cursor = app.docs.edit_cursor();
    let msg = match cursor_span(spans, cursor) {
        None => Edit::Vertical { delta, width },
        Some(k) => {
            let want_x = app
                .docs
                .edit_want_x()
                .unwrap_or_else(|| spans[k].x_of(cursor));
            let target = (k as isize + delta).clamp(0, spans.len() as isize - 1) as usize;
            let (row, col) = spans[target].at_x(want_x);
            Edit::Place { row, col, want_x }
        }
    };
    files_apply::docs_msg(app, cmds, docs::Msg::Editor(msg));
}
