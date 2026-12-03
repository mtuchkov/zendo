//! The rows of the note pane in the model, in read mode and in write mode: up to the screen and
//! the margin (DOC-10), and the blocks of the window rendered before the view draws them (DOC-25).
use super::*;
use std::ops::Range;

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
        let rows = window_of(app, usize::from(read.height));
        send_read(app, cmds, (key, head), read, rows);
    }
    app.docs.writer.document().map(|d| std::rc::Rc::clone(d.geometry()))
}

/// Read mode: when the rows of the screen and half of the margin, or of the screen above it, meet
/// a block that is not current, the model makes the blocks of the screen and the margin current
/// (DOC-25); its new rows, none when it did not.
pub(super) fn fit_read_window(app: &mut App, cmds: &mut Commands, area: Rect) -> Option<std::rc::Rc<crate::core::editor::Geometry>> {
    let height = usize::from(crate::core::ui::read_area(app, area).1.height);
    let near = app.docs.writer.view().scroll() + height + margin(height) / 2;
    read_rows_current(app, cmds, area, window_of(app, height).start..near, window_of(app, height))
}

/// Read mode: when the rows `check` of the view meet a block that is not current, the model makes
/// the blocks of the rows `rows` current; its new rows, none when it did not (DOC-25).
pub(super) fn read_rows_current(app: &mut App, cmds: &mut Commands, area: Rect, check: Range<usize>, rows: Range<usize>) -> Option<std::rc::Rc<crate::core::editor::Geometry>> {
    let note = crate::core::app::info::note(app)?;
    let read = crate::core::ui::read_area(app, area).1;
    let (key, head) = crate::core::ui::read_key(app, note, usize::from(read.width));
    let body = |r: Range<usize>| r.start.saturating_sub(head.len())..r.end.saturating_sub(head.len());
    let current = app.docs.writer.document().filter(|d| d.key() == key).map(|d| d.kept().current_in(body(check)))?;
    if current {
        return None;
    }
    send_read(app, cmds, (key, head), read, rows);
    app.docs.writer.document().map(|d| std::rc::Rc::clone(d.geometry()))
}

/// The text that read mode shows under the key `key` with the head rows `head`, for the column
/// `read`, with the rows `rows` current.
fn send_read(app: &mut App, cmds: &mut Commands, (key, head): (u64, Vec<String>), read: Rect, rows: Range<usize>) {
    let Some(note) = crate::core::app::info::note(app) else { return };
    let src = crate::core::ui::doc_lines(app, note).iter().map(|line| (line.clone(), crate::text::markdown::Mark::None)).collect();
    let change = crate::core::editor::DocumentChange { key, path: note.path.clone(), src, width: usize::from(read.width), head, limit: Some(rows) };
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
    let rows = window_of(app, usize::from(col.height));
    send(app, cmds, (key, col), rows);
}

/// The view of write mode follows the cursor to rows whose blocks are not current: when the screen
/// and half of the margin, or the screen above it, meet one, the model makes the blocks of the
/// screen and the margin current (DOC-25). True when it did.
pub(super) fn fit_window(app: &mut App, cmds: &mut Commands) -> bool {
    let height = usize::from(written_column(app).height);
    let near = app.docs.writer.view().scroll() + height + margin(height) / 2;
    written_rows_current(app, cmds, window_of(app, height).start..near, window_of(app, height))
}

/// Write mode: when the rows `check` meet a block that is not current, the model makes the blocks
/// of the rows `rows` current (DOC-25). The rows of the view stand for the rows of the text: the
/// rows of the head are fewer than a screen. True when it did.
pub(super) fn written_rows_current(app: &mut App, cmds: &mut Commands, check: Range<usize>, rows: Range<usize>) -> bool {
    if app.docs.writer.float().is_some() || !app.sized {
        return false;
    }
    let col = written_column(app);
    let key = crate::core::ui::write_key(app, usize::from(col.width));
    let current = app.docs.writer.document().filter(|d| d.key() == key).is_none_or(|d| d.kept().current_in(check));
    if current {
        return false;
    }
    send(app, cmds, (key, col), rows);
    true
}

/// The text of the editor under the key `key` for the column `col`, with the rows `rows` current:
/// the model renders from the first block that changed, or with the same key, makes the blocks of
/// the rows current.
fn send(app: &mut App, cmds: &mut Commands, (key, col): (u64, Rect), rows: Range<usize>) {
    let path = app.docs.writer.path().cloned().unwrap_or_default();
    let src = app.docs.writer.editor().lines.iter().map(|line| (line.clone(), crate::text::markdown::Mark::None)).collect();
    let change = crate::core::editor::DocumentChange { key, path, src, width: usize::from(col.width), head: vec![], limit: Some(rows) };
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Document(change)));
}

/// The rows of the view that must be current for a screen of `height` rows: the screen, the margin
/// after it, and a screen above it, which holds the head (DOC-10, DOC-25).
fn window_of(app: &App, height: usize) -> Range<usize> {
    let scroll = app.docs.writer.view().scroll();
    scroll.saturating_sub(height)..scroll + height + margin(height)
}
