//! The edits of the editor that the writer does as a whole: a new title, and the shared rich
//! edits (TEXT-4 to TEXT-6, FLOAT-18).
use super::Out;
use crate::text::edit;
use crate::text::editor::Editor;

/// The text `new`, with the lines that came at the top before the cursor.
pub(super) fn retitle(e: &mut Editor, new: &str) {
    let shift = new
        .split('\n')
        .count()
        .saturating_sub(e.text().split('\n').count());
    let (row, col, anchor) = (e.row + shift, e.col, e.anchor.map(|(r, c)| (r + shift, c)));
    e.set_text(new);
    e.row = row.min(e.lines.len() - 1);
    e.col = col.min(e.lines[e.row].chars().count());
    e.anchor = anchor;
    e.dirty = true;
}

/// A shared rich edit of the name `act`: the text that it copied, and whether it changed the text.
pub(super) fn rich(e: &mut Editor, act: &str) -> Vec<Out> {
    let Some((changed, copied)) = edit::rich_edit(e, act) else {
        return vec![Out::Unused];
    };
    copied
        .map(Out::Copy)
        .into_iter()
        .chain(changed.then_some(Out::Edited))
        .collect()
}
