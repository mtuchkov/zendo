//! The rows of the note pane in the model, in read mode and in write mode: up to the screen and
//! the margin (DOC-10), and the blocks of the window rendered before the view draws them (DOC-25).
use super::*;

/// The rows of the read view in the note pane, which the model keeps: they follow the text of the
/// document, its head and the width, and only the blocks that changed render again, up to the
/// screen and the margin (DOC-2, DOC-7, DOC-8, DOC-10). The view draws its window from them.
pub(super) fn fit_document(app: &mut App, cmds: &mut Commands, area: Rect) -> Option<std::rc::Rc<crate::core::editor::Geometry>> {
    let Some(note) = crate::core::app::info::note(app) else {
        // A peek that waits for its version keeps the blocks: a key that ends it fits first.
        if app.docs.writer.document().is_some() && app.docs.files.peek().on.is_none() {
            crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::NoDocument));
        }
        return None;
    };
    let read = crate::core::ui::read_area(app, area).1;
    let (key, head) = crate::core::ui::read_key(app, note, usize::from(read.width));
    if app.docs.writer.document().is_none_or(|d| d.key() != key) {
        send_read(app, cmds, (key, head), read);
    }
    app.docs.writer.document().map(|d| std::rc::Rc::clone(d.geometry()))
}

/// Read mode: when the bottom of the screen comes within half of the margin of the first block
/// that is not current, the model renders on from it up to the end of the screen and the margin
/// (DOC-25); its new rows, none when it did not.
pub(super) fn fit_read_window(app: &mut App, cmds: &mut Commands, area: Rect) -> Option<std::rc::Rc<crate::core::editor::Geometry>> {
    let note = crate::core::app::info::note(app)?;
    let read = crate::core::ui::read_area(app, area).1;
    let (key, head) = crate::core::ui::read_key(app, note, usize::from(read.width));
    let stale = app.docs.writer.document().filter(|d| d.key() == key).and_then(|d| d.kept().stale())?;
    let height = usize::from(read.height);
    if stale + head.len() >= near_of(app, height) {
        return None;
    }
    send_read(app, cmds, (key, head), read);
    app.docs.writer.document().map(|d| std::rc::Rc::clone(d.geometry()))
}

/// The text that read mode shows under the key `key` with the head rows `head`, for the column
/// `read`, up to the screen and the margin.
fn send_read(app: &mut App, cmds: &mut Commands, (key, head): (u64, Vec<String>), read: Rect) {
    let Some(note) = crate::core::app::info::note(app) else { return };
    let src = crate::core::ui::doc_lines(app, note).iter().map(|line| (line.clone(), crate::text::markdown::Mark::None)).collect();
    let change = crate::core::editor::DocumentChange { key, path: note.path.clone(), src, width: usize::from(read.width), head, limit: Some(limit_of(app, read.height)) };
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Document(change)));
}

/// Write mode of the note pane: the model keeps the rows of the text of the editor, keyed by its
/// version and the width, and only the blocks that changed render again, up to the screen and the
/// margin (DOC-2, DOC-7, DOC-10).
/// The view of write mode styles the blocks of its window from them (DOC-10).
pub(super) fn fit_written(app: &mut App, cmds: &mut Commands) {
    if app.docs.writer.float().is_some() || !app.sized {
        return;
    }
    let col = written_column(app);
    let key = crate::core::ui::write_key(app, usize::from(col.width));
    if app.docs.writer.document().is_some_and(|d| d.key() == key) {
        return;
    }
    send(app, cmds, key, col);
}

/// The view of write mode follows the cursor to rows whose blocks are not current: when the bottom
/// of the screen comes within half of the margin of the first of them, the model renders on from it
/// up to the end of the screen and the margin (DOC-25). True when it did.
pub(super) fn fit_window(app: &mut App, cmds: &mut Commands) -> bool {
    if app.docs.writer.float().is_some() || !app.sized {
        return false;
    }
    let col = written_column(app);
    let key = crate::core::ui::write_key(app, usize::from(col.width));
    let height = usize::from(col.height);
    let near = near_of(app, height);
    let stale = app.docs.writer.document().filter(|d| d.key() == key).and_then(|d| d.kept().stale());
    if stale.is_none_or(|row| row >= near) {
        return false;
    }
    send(app, cmds, key, col);
    true
}

/// The text of the editor under the key `key` for the column `col`, up to the screen and the
/// margin: the model renders from the first block that changed, or with the same key, from the
/// first block that is not current.
fn send(app: &mut App, cmds: &mut Commands, key: u64, col: Rect) {
    let path = app.docs.writer.path().cloned().unwrap_or_default();
    let src = app.docs.writer.editor().lines.iter().map(|line| (line.clone(), crate::text::markdown::Mark::None)).collect();
    let change = crate::core::editor::DocumentChange { key, path, src, width: usize::from(col.width), head: vec![], limit: Some(limit_of(app, col.height)) };
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Document(change)));
}

/// The rows of the document that an edit renders at most: to the end of the screen of `height`
/// rows, and the margin after it (DOC-10).
fn limit_of(app: &App, height: u16) -> usize {
    app.docs.writer.view().scroll() + usize::from(height) + margin(usize::from(height))
}

/// The row that the first block that is not current must stay below: half of the margin after the
/// screen of `height` rows (DOC-25).
fn near_of(app: &App, height: usize) -> usize {
    app.docs.writer.view().scroll() + height + margin(height) / 2
}
