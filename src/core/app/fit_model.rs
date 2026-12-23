//! The rows of the note pane in the model, in read mode and in write mode: up to the screen and
//! the margin (DOC-10), and the blocks of the window rendered before the view draws them (DOC-25).
use super::{
    App, Commands, FITS, Pass, Rect, keep_read_places, margin, read_places, written_column,
};
use crate::core::app::{files_apply, fit, info};
use crate::core::editor::{DocumentBody, DocumentChange};
use crate::core::{docs, editor, ui};
use crate::text::{markdown, windows};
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
            files_apply::docs_msg(app, cmds, docs::Msg::Editor(editor::Msg::NoDocument));
        }
        return None;
    };
    let read = ui::read_area(app, area).1;
    let (key, head) = ui::read_key(app, pass, &note, usize::from(read.width));
    if app.docs.read_document_key() != Some(key) {
        let rows = window_of(app, pass, usize::from(read.height));
        send_read(app, cmds, pass, (key, head), read, rows);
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
    let (key, head) = ui::read_key(app, pass, &note, usize::from(read.width));
    let body = (
        check.start.saturating_sub(head.len()),
        check.end.saturating_sub(head.len()),
    );
    if app.docs.read_rows_current(key, body) != Some(false) {
        return false;
    }
    let (rows_of_head, places) = (head.len(), read_places(app, pass, head.len()));
    send_read(app, cmds, pass, (key, head), read, rows);
    if app.docs.read_document_key().is_none() {
        return false;
    }
    places
        .into_iter()
        .for_each(|places| keep_read_places(app, cmds, pass, places, rows_of_head));
    true
}

/// The text that read mode shows under the key `key` with the head rows `head`, for the column
/// `read`, with the rows `rows` current.
/// A render of a window under the same key copies no line: the model has the text (D22-3); nor
/// does a new head or width of the text of before, as the recap shown or a resize (BUDGET-1).
fn send_read(
    app: &mut App,
    cmds: &mut Commands,
    pass: Pass,
    (key, head): (u64, Vec<String>),
    read: Rect,
    rows: Range<usize>,
) {
    let Some(note) = info::note_facts(app) else {
        return;
    };
    let stamp = ui::read_body(app, pass, &note);
    let same = app.docs.read_same_text(key, stamp, note.path);
    // A text that the note pane holds is read from its editor (DOC-1).
    let held = ui::held_editor(app, pass, &note).is_some();
    let lines = |app| {
        ui::doc_lines(app, pass, &note)
            .iter()
            .map(|line| (line.clone(), markdown::Mark::None))
            .collect()
    };
    let src = if same || held { Vec::new() } else { lines(app) };
    let body = Some(DocumentBody {
        stamp,
        held,
        plain: plain(app, note.body.len()),
    });
    let change = DocumentChange {
        key,
        path: note.path.to_path_buf(),
        src,
        body,
        width: usize::from(read.width),
        head,
        limit: Some(rows),
        live: None,
    };
    files_apply::docs_msg(
        app,
        cmds,
        docs::Msg::Editor(editor::Msg::Document(Box::new(change))),
    );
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
    let key = ui::write_key(app, pass, usize::from(col.width));
    let at = ui::live_at(app, pass);
    match app.docs.written_live_in(pass, key) {
        Some(live) if live == Some(at) => {}
        Some(_) => editor_msg(app, cmds, pass, editor::Msg::Live(at)),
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
    let head = plan.shown.head.len();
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
/// the model renders from the first block that changed, which the editor names, or with the same
/// key, makes the blocks of the rows current; no line is copied into the message (DOC-7).
fn send(
    app: &mut App,
    cmds: &mut Commands,
    pass: Pass,
    (key, col): (u64, Rect),
    rows: Range<usize>,
) {
    let path = app.docs.path_in(pass).cloned().unwrap_or_default();
    let live = Some(ui::live_at(app, pass));
    // Write mode names no stamp; the size of the note says whether it shows as plain rows.
    let len = info::note_facts(app)
        .filter(|note| note.path == path)
        .map_or(0, |note| note.body.len());
    let body = Some(DocumentBody {
        plain: plain(app, len),
        ..Default::default()
    });
    let change = DocumentChange {
        key,
        path,
        src: Vec::new(),
        body,
        width: usize::from(col.width),
        head: vec![],
        limit: Some(rows),
        live,
    };
    editor_msg(app, cmds, pass, editor::Msg::Written(Box::new(change)));
}

/// The message `msg` for the editor of the pass: of the note pane behind a float (FLOAT-8), else
/// the one in front, the float while one is open.
fn editor_msg(app: &mut App, cmds: &mut Commands, pass: Pass, msg: editor::Msg) {
    let msg = if pass == Pass::Screen {
        editor::Msg::Screen(Box::new(msg))
    } else {
        msg
    };
    files_apply::docs_msg(app, cmds, docs::Msg::Editor(msg));
}

/// The rows of the view that must be current for a screen of `height` rows: the screen, the margin
/// after it, and a screen above it, which holds the head (DOC-10, DOC-25).
fn window_of(app: &App, pass: Pass, height: usize) -> Range<usize> {
    let scroll = app.docs.read_scroll_in(pass);
    scroll.saturating_sub(height)..scroll + height + margin(height)
}

/// The note pane holds the open document, when it holds another one: a load that changes the open
/// document reaches the held text as a change of the library (`Docs::loaded`).
pub(crate) fn hold_document(app: &mut App, cmds: &mut Commands) {
    // The document of the library, not the version that the user peeks at (FILES-45).
    let Some(path) = app.docs.library_view().current.cloned() else {
        return;
    };
    if app
        .docs
        .held_version()
        .is_some_and(|(held, _)| held == path)
    {
        return;
    }
    let Some(text) = app.docs.text_of(&path) else {
        return;
    };
    let text = text.trim_end_matches('\n').to_string();
    files_apply::docs_msg(
        app,
        cmds,
        docs::Msg::Editor(editor::Msg::Hold { path, text }),
    );
}

/// Whether a note of `len` bytes shows as plain rows: past the budget of the windows of a document,
/// where it stays whole while it is open (A6W-121).
fn plain(app: &App, len: usize) -> bool {
    len as u64 > app.machine.plain_past.unwrap_or(windows::BUDGET)
}
