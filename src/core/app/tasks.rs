//! A click on the box of a task checks it, or opens it again, in read mode and in write mode
//! (TEXT-14).
use super::{App, Commands, Pass};
use crate::core::app::{files, files_apply, fit, info};
use crate::core::docs::editor;
use crate::core::{docs, ui};
use crate::text::markdown::{TASK_DONE, TASK_OPEN, task_box, toggle_task};
use crate::text::select;

/// A click at `dx`, `dy` of the note: true when it hit the box of a task and changed it.
pub(in crate::core) fn click_task(
    app: &mut App,
    cmds: &mut Commands,
    dy: usize,
    dx: usize,
) -> bool {
    let at = app.docs.read_scroll() + dy;
    if app.docs.writing() {
        return click_task_in_write(app, cmds, at, dx);
    }
    let row = app
        .docs
        .read_row_text(fit::shown_key(app, Pass::Front), at)
        .unwrap_or_default()
        .to_string();
    let under = row.chars().nth(select::col_at(&row, dx));
    if !under.is_some_and(|c| c == TASK_OPEN || c == TASK_DONE) {
        return false;
    }
    let Some(note) = info::note_facts(app) else {
        return false;
    };
    let (path, mut lines) = (
        note.path.to_path_buf(),
        ui::doc_lines(app, &note).into_owned(),
    );
    let key = fit::shown_key(app, Pass::Front);
    let hit = (0..lines.len())
        .find(|i| app.docs.read_row_of_line(key, *i) == Some(at) && task_box(&lines[*i]).is_some());
    let Some(i) = hit else { return false };
    lines[i] = toggle_task(&lines[i]).unwrap_or_default();
    files::write_doc(
        app,
        cmds,
        path,
        format!("{}\n", lines.join("\n").trim_end()),
    );
    true
}

/// Write mode: the box is where the row of the task starts; on the cursor row the source shows,
/// and the box is the `[ ]` after the bullet.
fn click_task_in_write(app: &mut App, cmds: &mut Commands, at: usize, dx: usize) -> bool {
    let plan = fit::written(app, Pass::Front);
    let spans = &plan.rows.spans;
    let Some(k) = spans.iter().position(|s| s.row == at) else {
        return false;
    };
    // The first row of its line starts in the indent of the line: the source decides, not the
    // spans, which keep only the rows around the view and the cursor (BUDGET-1).
    let (line, col) = spans[k].chars.first().map_or(spans[k].end, |c| c.0);
    let first = |l: &str| l.chars().take(col).all(char::is_whitespace);
    let Some(text) = app
        .docs
        .edit_line(line)
        .filter(|l| first(l) && task_box(l).is_some())
    else {
        return false;
    };
    let indent = text.len() - text.trim_start().len();
    let shown = indent.min(8);
    let on_box = if line == app.docs.edit_cursor().0 {
        (indent + 2..indent + 5).contains(&dx)
    } else {
        (shown..shown + 2).contains(&dx)
    };
    if !on_box {
        return false;
    }
    let text = toggle_task(app.docs.edit_line(line).unwrap_or_default()).unwrap_or_default();
    files_apply::docs_msg(
        app,
        cmds,
        docs::Msg::Editor(editor::Msg::Line { row: line, text }),
    );
    files_apply::docs_msg(app, cmds, docs::Msg::Editor(editor::Msg::Touch));
    true
}
