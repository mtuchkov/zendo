//! The rows of the note pane in the model, in read mode and in write mode: up to the screen and
//! the margin (DOC-10), and the blocks of the window rendered before the view draws them (DOC-25).
use super::{App, Commands, FITS, Pass, Rect, margin, written_column};
use std::ops::Range;

/// The rows of the read view in the note pane, which the model keeps: they follow the text of the
/// document, its head and the width, and only the blocks that changed render again, up to the
/// screen and the margin (DOC-2, DOC-7, DOC-8, DOC-10). The view draws its window from them.
pub(super) fn fit_document(app: &mut App, cmds: &mut Commands, pass: Pass, area: Rect) -> Option<std::rc::Rc<crate::core::editor::Geometry>> {
    let Some(note) = crate::core::app::info::note(app) else {
        // A peek that waits for its version keeps the blocks: a key that ends it fits first.
        if app.docs.writer().seen(pass).document().is_some() && app.docs.library_view().peek.is_none() {
            crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::NoDocument));
        }
        return None;
    };
    let read = crate::core::ui::read_area(app, area).1;
    let (key, head) = crate::core::ui::read_key(app, pass, note, usize::from(read.width));
    if app.docs.writer().seen(pass).document().is_none_or(|d| d.key() != key) {
        let rows = window_of(app, pass, usize::from(read.height));
        send_read(app, cmds, pass, (key, head), read, rows);
    }
    app.docs.writer().seen(pass).document().map(|d| std::rc::Rc::clone(d.geometry()))
}

/// A note pane that does not show: the model keeps the rows of the read view for `area`, the main
/// area, with the blocks of its window current, as for a pane that shows (DOC-25, BUDGET-1).
pub(super) fn fit_hidden(app: &mut App, cmds: &mut Commands, pass: Pass, area: Rect) {
    if fit_document(app, cmds, pass, area).is_some() {
        (0..FITS).any(|_| fit_read_window(app, cmds, pass, area).is_none());
    }
}

/// Read mode: when the rows of the screen and half of the margin, or of the screen above it, meet
/// a block that is not current, the model makes the blocks of the screen and the margin current
/// (DOC-25); its new rows, none when it did not.
pub(super) fn fit_read_window(app: &mut App, cmds: &mut Commands, pass: Pass, area: Rect) -> Option<std::rc::Rc<crate::core::editor::Geometry>> {
    let height = usize::from(crate::core::ui::read_area(app, area).1.height);
    let near = app.docs.writer().seen(pass).view().scroll() + height + margin(height) / 2;
    read_rows_current(app, cmds, pass, area, window_of(app, pass, height).start..near, window_of(app, pass, height))
}

/// Read mode: when the rows `check` of the view meet a block that is not current, the model makes
/// the blocks of the rows `rows` current; its new rows, none when it did not (DOC-25).
pub(super) fn read_rows_current(app: &mut App, cmds: &mut Commands, pass: Pass, area: Rect, check: Range<usize>, rows: Range<usize>) -> Option<std::rc::Rc<crate::core::editor::Geometry>> {
    let note = crate::core::app::info::note(app)?;
    let read = crate::core::ui::read_area(app, area).1;
    let (key, head) = crate::core::ui::read_key(app, pass, note, usize::from(read.width));
    let body = |r: Range<usize>| r.start.saturating_sub(head.len())..r.end.saturating_sub(head.len());
    let current = app.docs.writer().seen(pass).document().filter(|d| d.key() == key).map(|d| d.kept().current_in(body(check)))?;
    if current {
        return None;
    }
    let (rows_of_head, places) = (head.len(), read_places(app, pass, head.len()));
    send_read(app, cmds, pass, (key, head), read, rows);
    let shown = app.docs.writer().seen(pass).document().map(|d| std::rc::Rc::clone(d.geometry()))?;
    places.into_iter().for_each(|places| keep_read_places(app, cmds, pass, places, (&shown, rows_of_head)));
    Some(shown)
}

/// The read cursor on its row of the view, and the places in the text of the cursor and of the
/// other end of the selection: rows of blocks that are current, under `head` rows of the head.
type ReadPlaces = (usize, (usize, isize), Option<(usize, isize)>);

/// The places of the read cursor and of the other end of the selection, when both are on rows of
/// blocks that are current, which a render of other blocks keeps (D22-2).
fn read_places(app: &App, pass: Pass, head: usize) -> Option<ReadPlaces> {
    let kept = app.docs.writer().seen(pass).document()?.kept();
    let place = |row: usize| row.checked_sub(head).filter(|&r| kept.current_in(r..r + 1)).and_then(|r| kept.place_of_row(r));
    let v = app.docs.writer().seen(pass).view();
    let anchor = match v.anchor() {
        Some(a) => Some(place(a.0)?),
        None => None,
    };
    Some((v.row(), place(v.row())?, anchor))
}

/// After a render of other blocks of the same text, the read cursor and the other end of the
/// selection go to the new rows of their places, and the cursor keeps its row on the screen: no
/// map from a row to the text and back, which is not the same on each row of a table (DOC-4,
/// D22-2). Their place in the text is the one of the new rows.
fn keep_read_places(app: &mut App, cmds: &mut Commands, pass: Pass, (row, cursor, anchor): ReadPlaces, (shown, head): (&crate::core::editor::Geometry, usize)) {
    let Some(kept) = app.docs.writer().seen(pass).document().map(|d| d.kept()) else { return };
    let Some(now) = kept.row_of_place(cursor).map(|r| head + r) else { return };
    let anchor = anchor.and_then(|a| kept.row_of_place(a)).map(|r| head + r);
    let scroll = (app.docs.writer().seen(pass).view().scroll() + now).saturating_sub(row);
    super::reader(app, pass, crate::core::editor::read::Msg::RowsMoved { scroll, row: now, anchor });
    if let Some(at) = app.docs.writer().seen(pass).view().at().filter(|at| at.key != shown.key) {
        let at = crate::core::editor::TextPlace { key: shown.key, ..at.clone() };
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(super::of_pass(pass, crate::core::editor::read::Msg::Remember(at))));
    }
}

/// The text that read mode shows under the key `key` with the head rows `head`, for the column
/// `read`, with the rows `rows` current.
/// A render of a window under the same key copies no line: the model has the text (D22-3); nor
/// does a new head or width of the text of before, as the recap shown or a resize (BUDGET-1).
fn send_read(app: &mut App, cmds: &mut Commands, pass: Pass, (key, head): (u64, Vec<String>), read: Rect, rows: Range<usize>) {
    let Some(note) = crate::core::app::info::note(app) else { return };
    let stamp = crate::core::ui::read_body(app, pass, note);
    let same = app.docs.writer().seen(pass).document().is_some_and(|d| (d.key() == key || d.body() == Some(stamp)) && d.path() == note.path);
    // A text that the note pane holds is read from its editor (DOC-1).
    let held = crate::core::ui::held_editor(app, pass, note).is_some();
    let lines = |app| crate::core::ui::doc_lines(app, pass, note).iter().map(|line| (line.clone(), crate::text::markdown::Mark::None)).collect();
    let src = if same || held { Vec::new() } else { lines(app) };
    let body = Some(crate::core::editor::DocumentBody { stamp, held, plain: plain(app, note.body().len()) });
    let change = crate::core::editor::DocumentChange { key, path: note.path.clone(), src, body, width: usize::from(read.width), head, limit: Some(rows), live: None };
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Document(Box::new(change))));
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
    let key = crate::core::ui::write_key(app, pass, usize::from(col.width));
    let at = crate::core::ui::live_at(app, pass);
    match app.docs.writer().seen(pass).written_document().filter(|d| d.key() == key) {
        Some(d) if d.live().is_some_and(|l| (l.cursor, l.raw) == at) => {}
        Some(_) => editor_msg(app, cmds, pass, crate::core::editor::Msg::Live(at)),
        None => {
            let rows = window_of(app, pass, usize::from(col.height));
            send(app, cmds, pass, (key, col), rows);
        }
    }
}

/// The view of write mode follows the cursor to rows whose blocks are not current: when the screen
/// and half of the margin, or the screen above it, meet one, the model makes the blocks of the
/// screen and the margin current (DOC-25). True when it did.
pub(super) fn fit_window(app: &mut App, cmds: &mut Commands, pass: Pass) -> bool {
    let height = usize::from(written_column(app, pass).height);
    let near = app.docs.writer().seen(pass).view().scroll() + height + margin(height) / 2;
    written_rows_current(app, cmds, pass, window_of(app, pass, height).start..near, window_of(app, pass, height))
}

/// Write mode: when the rows `check` of the view meet a block that is not current, the model makes
/// the blocks of the rows `rows` of the view current (DOC-25). The rows of the model are the rows of
/// the view under the head (D22-1). True when it did.
pub(super) fn written_rows_current(app: &mut App, cmds: &mut Commands, pass: Pass, check: Range<usize>, rows: Range<usize>) -> bool {
    if !app.sized {
        return false;
    }
    let col = written_column(app, pass);
    let key = crate::core::ui::write_key(app, pass, usize::from(col.width));
    let Some(kept) = app.docs.writer().seen(pass).written_document().filter(|d| d.key() == key).map(|d| d.kept()) else { return false };
    // The head is shorter than a screen: rows that are current wherever it ends ask for no plan
    // (BUDGET-1).
    if kept.current_in(check.start.saturating_sub(usize::from(col.height))..check.end) {
        return false;
    }
    let plan = crate::core::app::fit::written(app, pass);
    let head = plan.shown.head.len();
    let body = |r: Range<usize>| r.start.saturating_sub(head)..r.end.saturating_sub(head);
    if kept.current_in(body(check)) {
        return false;
    }
    let top = written_anchor(app, pass, head, (plan.vrow, usize::from(plan.col.height)));
    send(app, cmds, pass, (key, col), body(rows));
    // The text on the screen stays where it was: the scroll moves by the rows that the blocks
    // above the cursor, or above the screen, gained or lost (D22-1).
    let now = top.and_then(|(row, place)| Some((row, app.docs.writer().seen(pass).written_document()?.kept().row_of_place(place)?)));
    if let Some((row, now)) = now {
        let v = app.docs.writer().seen(pass).view();
        let scroll = v.scroll().saturating_add(now).saturating_sub(row);
        let (row, anchor) = (v.row(), v.anchor().map(|a| a.0));
        super::reader(app, pass, crate::core::editor::read::Msg::RowsMoved { scroll, row, anchor });
    }
    true
}

/// The row of the model that the screen of write mode keeps through a render, and its place in the
/// text: the line of the cursor while the cursor is on the screen, so that it keeps its row on the
/// screen as the view put it, else the top row of the screen; none while the screen starts in the
/// head (D22-1).
fn written_anchor(app: &App, pass: Pass, head: usize, (vrow, height): (usize, usize)) -> Option<(usize, (usize, isize))> {
    let (kept, scroll) = (app.docs.writer().seen(pass).written_document()?.kept(), app.docs.writer().seen(pass).view().scroll());
    if (scroll..scroll + height).contains(&vrow) {
        let place = (app.docs.writer().seen(pass).editor().row, 0);
        return Some((kept.row_of_place(place)?, place));
    }
    let row = scroll.checked_sub(head)?;
    Some((row, kept.place_of_row(row)?))
}

/// The text of the editor under the key `key` for the column `col`, with the rows `rows` current:
/// the model renders from the first block that changed, which the editor names, or with the same
/// key, makes the blocks of the rows current; no line is copied into the message (DOC-7).
fn send(app: &mut App, cmds: &mut Commands, pass: Pass, (key, col): (u64, Rect), rows: Range<usize>) {
    let path = app.docs.writer().seen(pass).path().cloned().unwrap_or_default();
    let live = Some(crate::core::ui::live_at(app, pass));
    // Write mode names no stamp; the size of the note says whether it shows as plain rows.
    let len = crate::core::app::info::note(app).filter(|note| note.path == path).map_or(0, |note| note.body().len());
    let body = Some(crate::core::editor::DocumentBody { plain: plain(app, len), ..Default::default() });
    let change = crate::core::editor::DocumentChange { key, path, src: Vec::new(), body, width: usize::from(col.width), head: vec![], limit: Some(rows), live };
    editor_msg(app, cmds, pass, crate::core::editor::Msg::Written(Box::new(change)));
}

/// The message `msg` for the editor of the pass: of the note pane behind a float (FLOAT-8), else
/// the one in front, the float while one is open.
fn editor_msg(app: &mut App, cmds: &mut Commands, pass: Pass, msg: crate::core::editor::Msg) {
    let msg = if pass == Pass::Screen { crate::core::editor::Msg::Screen(Box::new(msg)) } else { msg };
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(msg));
}

/// The rows of the view that must be current for a screen of `height` rows: the screen, the margin
/// after it, and a screen above it, which holds the head (DOC-10, DOC-25).
fn window_of(app: &App, pass: Pass, height: usize) -> Range<usize> {
    let scroll = app.docs.writer().seen(pass).view().scroll();
    scroll.saturating_sub(height)..scroll + height + margin(height)
}

/// The note pane holds the open document, when it holds another one: a load that changes the open
/// document reaches the held text as a change of the library (`Docs::loaded`).
pub(crate) fn hold_document(app: &mut App, cmds: &mut Commands) {
    // The document of the library, not the version that the user peeks at (FILES-45).
    let Some(path) = app.docs.library_view().current.cloned() else { return };
    if app.docs.writer().held().is_some_and(|(held, _)| held == path) {
        return;
    }
    let Some(text) = app.docs.text_of(&path) else { return };
    let text = text.trim_end_matches('\n').to_string();
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Hold { path, text }));
}

/// Whether a note of `len` bytes shows as plain rows: past the budget of the windows of a document,
/// where it stays whole while it is open (A6W-121).
fn plain(app: &App, len: usize) -> bool {
    len as u64 > app.machine.plain_past.unwrap_or(crate::text::windows::BUDGET)
}
