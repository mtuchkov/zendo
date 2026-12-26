//! The rows of the note pane in the model, in read mode and in write mode: up to the screen and
//! the margin (DOC-10), and the blocks of the window rendered before the view draws them (DOC-25).
use super::{
    App, Commands, FITS, Pass, Rect, keep_read_places, margin, read_places, written_column,
};
use crate::core::app::{files_apply, fit, info};
use crate::core::{docs, ui};
use crate::text::windows;
use std::ops::Range;

/// The rows of the read view in the note pane, which the model keeps: they follow the text of the
/// document, its head and the width, and only the blocks that changed render again, up to the
/// screen and the margin (DOC-2, DOC-7, DOC-8, DOC-10). The view draws its window from them. The
/// key of the rows of the document, none while the model has none.
pub(super) fn fit_document(
    app: &mut App,
    cmds: &mut Commands,
    pass: Pass,
    area: Rect,
) -> Option<u64> {
    let Some(note) = info::note_facts(app) else {
        // A peek that waits for its version keeps the blocks: a key that ends it fits first.
        if app.docs.read_document_key().is_some() && app.docs.library_view().peek.is_none() {
            files_apply::docs_msg(app, cmds, docs::Msg::editor_no_document());
        }
        return None;
    };
    let read = ui::read_area(app, area).1;
    let (key, head) = ui::read_key(app, &note, usize::from(read.width));
    if app.docs.read_document_key() != Some(key) {
        let rows = window_of(app, pass, usize::from(read.height));
        send_read(app, cmds, (key, head), read, rows);
    }
    app.docs.read_document_key()
}

/// A note pane that does not show: the model keeps the rows of the read view for `area`, the main
/// area, with the blocks of its window current, as for a pane that shows (DOC-25, BUDGET-1).
pub(super) fn fit_hidden(app: &mut App, cmds: &mut Commands, pass: Pass, area: Rect) {
    if fit_document(app, cmds, pass, area).is_some() {
        (0..FITS).any(|_| !fit_read_window(app, cmds, pass, area));
    }
}

/// Read mode: when the rows of the screen and half of the margin, or of the screen above it, meet
/// a block that is not current, the model makes the blocks of the screen and the margin current
/// (DOC-25); true when it did.
pub(super) fn fit_read_window(app: &mut App, cmds: &mut Commands, pass: Pass, area: Rect) -> bool {
    let height = usize::from(ui::read_area(app, area).1.height);
    let near = app.docs.read_scroll_in(pass) + height + margin(height) / 2;
    read_rows_current(
        app,
        cmds,
        pass,
        area,
        window_of(app, pass, height).start..near,
        window_of(app, pass, height),
    )
}

/// Read mode: when the rows `check` of the view meet a block that is not current, the model makes
/// the blocks of the rows `rows` current; true when it did (DOC-25).
pub(super) fn read_rows_current(
    app: &mut App,
    cmds: &mut Commands,
    pass: Pass,
    area: Rect,
    check: Range<usize>,
    rows: Range<usize>,
) -> bool {
    let Some(note) = info::note_facts(app) else {
        return false;
    };
    let read = ui::read_area(app, area).1;
    let (key, head) = ui::read_key(app, &note, usize::from(read.width));
    let body = (
        check.start.saturating_sub(head.len()),
        check.end.saturating_sub(head.len()),
    );
    if app.docs.read_rows_current(key, body) != Some(false) {
        return false;
    }
    let (rows_of_head, places) = (head.len(), read_places(app, pass, head.len()));
    send_read(app, cmds, (key, head), read, rows);
    if app.docs.read_document_key().is_none() {
        return false;
    }
    places
        .into_iter()
        .for_each(|places| keep_read_places(app, cmds, pass, places, rows_of_head));
    true
}

/// The text that read mode shows under the key `key` with the head rows `head`, for the column
/// `read`, with the rows `rows` current: the docs group chooses the text and whether it copies a
/// line (D22-3, BUDGET-1).
fn send_read(
    app: &mut App,
    cmds: &mut Commands,
    (key, head): (u64, Vec<String>),
    read: Rect,
    rows: Range<usize>,
) {
    let Some(note) = info::note_facts(app) else {
        return;
    };
    let fit = docs::Fit::Read {
        key,
        head,
        width: usize::from(read.width),
        rows,
        stamp: ui::read_body(app, &note),
        plain_past: plain_past(app),
    };
    fit_msg(app, cmds, fit);
}

/// Write mode of the note pane and of the float: the model keeps the rows of the text of the
/// editor, keyed by its version and the width, and only the blocks that changed render again, up to
/// the screen and the margin (DOC-2, DOC-7, DOC-10); and the block of the cursor line with that
/// line as source, which follows the cursor (MODEL-7). The view of write mode colors the rows of
/// its window from them (DOC-10).
pub(super) fn fit_written(app: &mut App, cmds: &mut Commands, pass: Pass) {
    if !app.sized {
        return;
    }
    let col = written_column(app, pass);
    let fit = docs::Fit::Written {
        pass,
        key: ui::write_key(app, pass, usize::from(col.width)),
        width: usize::from(col.width),
        height: usize::from(col.height),
        margin: margin(usize::from(col.height)),
        live: ui::live_at(app, pass),
        plain_past: plain_past(app),
    };
    fit_msg(app, cmds, fit);
}

/// The view of write mode follows the cursor to rows whose blocks are not current: when the screen
/// and half of the margin, or the screen above it, meet one, the model makes the blocks of the
/// screen and the margin current (DOC-25). True when it did.
pub(super) fn fit_window(app: &mut App, cmds: &mut Commands, pass: Pass) -> bool {
    let height = usize::from(written_column(app, pass).height);
    let near = app.docs.read_scroll_in(pass) + height + margin(height) / 2;
    written_rows_current(
        app,
        cmds,
        pass,
        window_of(app, pass, height).start..near,
        window_of(app, pass, height),
    )
}

/// Write mode: when the rows `check` of the view meet a block that is not current, the model makes
/// the blocks of the rows `rows` of the view current (DOC-25). The rows of the model are the rows of
/// the view under the head (D22-1). True when it did.
pub(super) fn written_rows_current(
    app: &mut App,
    cmds: &mut Commands,
    pass: Pass,
    check: Range<usize>,
    rows: Range<usize>,
) -> bool {
    if !app.sized {
        return false;
    }
    let col = written_column(app, pass);
    let key = ui::write_key(app, pass, usize::from(col.width));
    // The head is shorter than a screen: rows that are current wherever it ends ask for no plan
    // (BUDGET-1).
    let above = check.start.saturating_sub(usize::from(col.height));
    if app.docs.written_current_in(pass, key, (above, check.end)) != Some(false) {
        return false;
    }
    let plan = fit::written(app, pass);
    let head = plan.head;
    let body = |r: Range<usize>| r.start.saturating_sub(head)..r.end.saturating_sub(head);
    let checked = body(check);
    if app
        .docs
        .written_current_in(pass, key, (checked.start, checked.end))
        != Some(false)
    {
        return false;
    }
    let view = (plan.vrow, usize::from(plan.col.height));
    let top = app.docs.written_anchor_in(pass, head, view);
    send(app, cmds, pass, (key, col), body(rows));
    // The text on the screen stays where it was: the scroll moves by the rows that the blocks
    // above the cursor, or above the screen, gained or lost (D22-1).
    if let Some(msg) = app.docs.written_moved_in(pass, top) {
        super::reader(app, pass, msg);
    }
    true
}

/// The text of the editor under the key `key` for the column `col`, with the rows `rows` current:
/// the docs group renders it with the cursor line of the pass (DOC-7).
fn send(
    app: &mut App,
    cmds: &mut Commands,
    pass: Pass,
    (key, col): (u64, Rect),
    rows: Range<usize>,
) {
    let fit = docs::Fit::WrittenRows {
        pass,
        key,
        width: usize::from(col.width),
        rows,
        live: ui::live_at(app, pass),
        plain_past: plain_past(app),
    };
    fit_msg(app, cmds, fit);
}

/// A fit of the rows that the docs group decides (DOC-10, DOC-25).
fn fit_msg(app: &mut App, cmds: &mut Commands, fit: docs::Fit) {
    files_apply::docs_msg(app, cmds, docs::Msg::Wish(docs::Wish::Fit(fit)));
}

/// The rows of the view that must be current for a screen of `height` rows: the screen, the margin
/// after it, and a screen above it, which holds the head (DOC-10, DOC-25).
fn window_of(app: &App, pass: Pass, height: usize) -> Range<usize> {
    app.docs.window_in(pass, height, margin(height))
}

/// The note pane holds the open document, when it holds another one: the docs group decides it
/// (DOC-1); a load that changes the open document reaches the held text as a change of the library
/// (`Docs::loaded`).
pub(in crate::core) fn hold_document(app: &mut App, cmds: &mut Commands) {
    fit_msg(app, cmds, docs::Fit::Hold);
}

/// The answer of an open came: the note pane holds the open document unless write mode is on; the
/// docs group decides it (DOC-1, DOC-9).
pub(in crate::core) fn hold_read(app: &mut App, cmds: &mut Commands) {
    fit_msg(app, cmds, docs::Fit::HoldRead);
}

/// The size of a note past which it shows as plain rows: the budget of the windows of a document,
/// where it stays whole while it is open (A6W-121).
fn plain_past(app: &App) -> u64 {
    app.machine.plain_past.unwrap_or(windows::BUDGET)
}
