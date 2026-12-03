//! The corrections that follow the geometry of the screen. They run at the end of each `update`,
//! with the same `layout` that the view draws into, so the model is correct before the draw
//! (LAYOUT-3).
use super::*;

/// Draw the screen at the time `at`, which the runtime reads for each frame (VIEW-2, VIEW-8).
/// The result names the elements of the frame for the mouse: the runtime keeps them, and
/// the model holds no place of a frame (MOUSE-2). A frame of another size than the model
/// has stays empty: the message with the new size is on its way (LAYOUT-4).
pub fn draw(app: &mut App, f: &mut ratatui::Frame, at: At) -> Vec<(Rect, Target)> {
    if f.area().as_size() != app.screen {
        return Vec::new();
    }
    // The screen behind a float shows with its own editor, without the float and the mouse
    // selection of the float. The view itself changes nothing.
    let Some(float) = app.docs.writer.take_float() else { return crate::core::ui::draw(f, app, at).hits() };
    let aside = app.pointer.set_aside();
    let behind = crate::core::ui::draw(f, app, at);
    app.pointer.bring_back(aside);
    app.docs.writer.set_float(float);
    crate::core::ui::draw_over(f, app, behind).hits()
}

/// Correct the model for the screen as it is now. With a float open, the screen behind it
/// has a state of its own, which gets the same corrections.
pub fn fit(app: &mut App, cmds: &mut Commands) {
    // A test changes the model with no message: the stack follows it before the draw.
    let open = overlays::open_now(app);
    app.overlays.follow(&open);
    app.side.update(crate::core::side::Msg::Follow(overlays::sides_now(app)));
    match app.docs.writer.take_float() {
        Some(mut float) => {
            fit_screen(app, cmds);
            // The float stands over the note pane of the screen behind it (FLOAT-8).
            float.rect = crate::core::ui::float_rect(app, &crate::core::ui::layout(app));
            app.docs.writer.set_float(float);
            fit_editor(app, &crate::core::ui::layout(app));
        }
        None => fit_screen(app, cmds),
    }
    // The button of a key follows the focus and the mode of the screen in front, also with a
    // float open (REKEY-30).
    app.rekey.follow((app.focus, app.docs.writer.mode(), app.overlays.top()));
    crate::core::app::files_open::rewrap(app, cmds);
}

/// The rows of the main area: the keys that move by a page take them.
pub(crate) fn view_height(app: &App) -> usize {
    usize::from(crate::core::ui::layout(app).main().height)
}

/// The panes on the screen, left to right.
pub(crate) fn visible(app: &App) -> Vec<Focus> {
    crate::core::ui::layout(app).panes().iter().map(|(pane, _)| *pane).collect()
}

/// The width of the text of the chat input, for the moves up and down in it.
pub(crate) fn input_width(app: &App) -> usize {
    let chat = crate::core::ui::layout(app).pane(Focus::Claude).map(|area| crate::core::ui::chat_places(app, area));
    chat.and_then(|places| places.rows).map_or(40, |rows| rows.in_w)
}

/// Write mode of the editor as the screen has it now: its rows for the keys and the mouse.
pub(crate) fn written(app: &App) -> crate::core::ui::WritePlan {
    let lay = crate::core::ui::layout(app);
    crate::core::ui::write_plan(app, lay.editor_area().unwrap_or_else(|| lay.main()))
}

#[path = "fit_model.rs"]
mod model;

/// Before a move of the cursor by `by` rows, the rows that it reaches are current, with half of the
/// margin around them, so that the move counts the rows of the whole render; the model makes them
/// current with the margin after them and a screen before them (DOC-25). In write mode the cursor is on the screen: the rows that it
/// reaches are the screen moved by `by`.
pub(crate) fn reach(app: &mut App, cmds: &mut Commands, by: isize) {
    let rows = |(lo, hi): (usize, usize), h: usize| (lo.saturating_sub(margin(h) / 2)..hi.saturating_add(margin(h) / 2), lo.saturating_sub(h)..hi.saturating_add(margin(h)));
    let scroll = app.docs.writer.view().scroll();
    if app.docs.writer.mode() == Mode::Write {
        let h = usize::from(written_column(app).height);
        let (check, rows) = rows((scroll.saturating_add_signed(by), (scroll + h).saturating_add_signed(by)), h);
        model::written_rows_current(app, cmds, check, rows);
        return;
    }
    let Some(area) = crate::core::ui::layout(app).note_area().filter(|_| app.sized) else { return };
    let h = usize::from(crate::core::ui::read_area(app, area).1.height);
    let to = app.docs.writer.view().row().saturating_add_signed(by);
    let (check, rows) = rows((to, to + 1), h);
    if let Some(shown) = model::read_rows_current(app, cmds, area, check, rows) {
        keep_text_place(app, cmds, &shown);
        app.docs.writer.view_mut().fit(&shown.text, h);
    }
}

/// The margin after the screen of `height` rows that an edit renders, the open point of DOC-10: a
/// quarter of a screen, so that a key that changes the state of all the lines after it renders
/// little more than the screen (BUDGET-1); a scroll renders on with DOC-25.
pub(crate) fn margin(height: usize) -> usize {
    height / 4
}

/// The renders of the window that the fit does at most before a draw: each follows the cursor to
/// the rows that the one before rendered (DOC-25).
pub(crate) const FITS: usize = 8;

/// The column of write mode as the screen has it now, with no rows made.
fn written_column(app: &App) -> Rect {
    let lay = crate::core::ui::layout(app);
    crate::core::ui::write_columns(app, lay.editor_area().unwrap_or_else(|| lay.main())).1
}

/// The width of the text column of the document on the screen.
pub fn text_width(app: &App) -> usize {
    let lay = crate::core::ui::layout(app);
    let area = lay.note_area().unwrap_or_else(|| lay.main());
    let read = app.docs.writer.mode() != Mode::Write && app.docs.writer.float().is_none();
    usize::from(if read { crate::core::ui::read_area(app, area).1.width } else { written_column(app).width })
}

/// The words of the document on the screen, its word limit, and the row of the word after
/// the limit.
pub(crate) fn words(app: &App) -> (usize, usize, Option<usize>) {
    if app.docs.writer.mode() == Mode::Write {
        let plan = written(app);
        return (plan.word_count, plan.word_limit, plan.over_limit);
    }
    let limit = crate::core::app::info::note(app).map_or(crate::core::app::DEFAULT_WORDS, |n| crate::core::app::info::word_limit_for(app, &n.path));
    let words = shown(app).words.clone();
    (words.iter().sum(), limit, crate::core::ui::over_limit(&words, limit))
}

/// The rows of the read view of the open document in the model, made now for the text, the head
/// and the width of read mode up to the screen and the margin (DOC-10): a switch from write mode
/// renders no whole document. The rows of `shown` while the note pane does not show.
pub(crate) fn read_model(app: &mut App, cmds: &mut Commands) -> std::rc::Rc<crate::core::editor::Geometry> {
    let area = crate::core::ui::layout(app).note_area().filter(|_| app.sized);
    area.and_then(|area| model::fit_document(app, cmds, area)).unwrap_or_else(|| shown(app))
}

/// The read view of the open document as the screen has it now: its rows for the keys and
/// the mouse. While the note pane does not show, the rows are the ones of the main area.
pub fn shown(app: &App) -> std::rc::Rc<crate::core::editor::Geometry> {
    let lay = crate::core::ui::layout(app);
    let area = lay.note_area().unwrap_or_else(|| lay.main());
    crate::core::ui::read_geometry(app, area).unwrap_or_default()
}

fn fit_screen(app: &mut App, cmds: &mut Commands) {
    // FILES-58: while the tree shows, it shows the open document, whatever changed it.
    if app.state.tree {
        app.docs.files.follow_current();
    }
    crate::core::work::review::drop_old_review(app, cmds);
    // The focus stays on a pane that is on the screen; the panes can depend on the focus.
    let visible: Vec<Focus> = crate::core::ui::layout(app).panes().iter().map(|(pane, _)| *pane).collect();
    if !visible.is_empty() {
        crate::core::app::input::keep_focus_in(app, &visible);
    }
    let lay = crate::core::ui::layout(app);
    // The terminals have the size of their areas (TERM-40), once the size of the screen is
    // known: a terminal does not start in a size that the screen does not have.
    let (rows, cols) = lay.terminal_size();
    let pane = lay.pane(Focus::Claude).map(|area| crate::core::ui::chat_places(app, area).terminal);
    if app.sized {
        crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::Resize { rows, cols }));
        pane.into_iter().for_each(|terminal| crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::ResizePane { rows: terminal.height, cols: terminal.width })));
    }
    // Read mode: the note pane holds the open document (DOC-1).
    if app.docs.writer.mode() != Mode::Write {
        hold_document(app, cmds);
    }
    // The cursor of the reader stays in the text, and the view follows it, with a margin.
    // The blocks of the window that the view follows to are current before the draw (DOC-25).
    if let Some(area) = lay.note_area().filter(|_| app.sized && app.docs.writer.mode() != Mode::Write)
        && let Some(mut shown) = model::fit_document(app, cmds, area)
    {
        let height = crate::core::ui::read_area(app, area).1.height;
        for _ in 0..FITS {
            keep_text_place(app, cmds, &shown);
            app.docs.writer.view_mut().fit(&shown.text, usize::from(height));
            // The next rows take the ones that stay from these, with no copy when none holds them.
            drop(std::mem::take(&mut shown));
            match model::fit_read_window(app, cmds, area) {
                Some(more) => shown = more,
                None => break,
            }
        }
    }
    // The model takes the text of the editor first: the view of write mode draws from it. The
    // blocks of the window that the view follows to are current before the draw (DOC-25).
    if app.docs.writer.mode() == Mode::Write {
        model::fit_written(app, cmds);
        fit_editor(app, &lay);
        for _ in 0..FITS {
            if !model::fit_window(app, cmds) {
                break;
            }
            fit_editor(app, &lay);
        }
    }
    fit_panes(app, &lay);
}

/// The read cursor is a place in the text (DOC-4): new rows of the same document, of another
/// width or text, put the cursor and the selection back on their places; a message of the reader
/// that moved the cursor in the update forgets its place, and the place follows the cursor.
fn keep_text_place(app: &mut App, cmds: &mut Commands, shown: &crate::core::editor::Geometry) {
    let Some(note) = crate::core::app::info::note(app) else { return };
    let doc = note.path.clone();
    let lines = crate::core::ui::doc_lines(app, note);
    let src: Vec<&str> = lines.iter().map(String::as_str).collect();
    let view = app.docs.writer.view();
    // A render of a window that left the rows of the cursor and of the other end as they were
    // keeps their places: the map from a row to the text and back is not the same on each row.
    let above = |row: usize| shown.kept.is_some_and(|(key, from)| view.at().is_some_and(|at| at.key == key) && row < from);
    let kept = above(view.cursor().0) && view.anchor().is_none_or(|a| above(a.0));
    let (msgs, at) = match view.at().filter(|at| at.doc == doc && at.key != shown.key) {
        Some(at) if kept => (vec![], crate::core::editor::TextPlace { key: shown.key, ..at.clone() }),
        Some(at) => put_back(shown, &src, at, (view.cursor(), view.anchor())),
        None => (vec![], place_of(shown, &src, doc, (view.cursor(), view.anchor()))),
    };
    let msgs = msgs.into_iter().chain((view.at() != Some(&at)).then_some(crate::core::editor::read::Msg::Remember(at)));
    for msg in msgs.collect::<Vec<_>>() {
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(msg));
    }
}

/// The cursor and the other end on the new rows, each on its place in the text with its
/// decoration; on the head they keep their rows.
fn put_back(shown: &crate::core::editor::Geometry, src: &[&str], at: &crate::core::editor::TextPlace, now: (crate::core::editor::Pos, Option<crate::core::editor::Pos>)) -> (Vec<crate::core::editor::read::Msg>, crate::core::editor::TextPlace) {
    let back = |p, lead| decorated(shown, crate::core::app::cursor_map::source_to_shown_in(&shown.text, &shown.rows, &shown.code, src, p), lead);
    let cursor = if at.in_head.0 { now.0 } else { back(at.cursor, at.lead.0) };
    let anchor = if at.in_head.1 { now.1 } else { at.anchor.map(|a| back(a, at.lead.1)) };
    (vec![crate::core::editor::read::Msg::PutBack { cursor, anchor }], crate::core::editor::TextPlace { key: shown.key, ..at.clone() })
}

/// The place `(row, col)` moved back over `lead` chars of decoration, as far as the row has only
/// decoration before it.
fn decorated(shown: &crate::core::editor::Geometry, (row, col): crate::core::editor::Pos, lead: usize) -> crate::core::editor::Pos {
    let text = shown.text.get(row).map_or("", String::as_str);
    let before = text.chars().take(col).collect::<Vec<_>>();
    let decoration = before.iter().rev().take_while(|c| !c.is_alphanumeric()).count();
    let only = decoration == before.len();
    (row, if only { col - lead.min(decoration) } else { col })
}

/// The place in the text of the cursor and of the other end, from the rows.
fn place_of(shown: &crate::core::editor::Geometry, src: &[&str], doc: std::path::PathBuf, (cursor, anchor): (crate::core::editor::Pos, Option<crate::core::editor::Pos>)) -> crate::core::editor::TextPlace {
    use crate::core::app::cursor_map::{shown_to_source_in, source_to_shown_in};
    let to_text = |p| shown_to_source_in(&shown.text, &shown.rows, &shown.code, src, p);
    // A place before the text of its row, on a bullet or a quote bar, keeps the chars between.
    let lead = |p: crate::core::editor::Pos, text| {
        let back = source_to_shown_in(&shown.text, &shown.rows, &shown.code, src, text);
        if back.0 == p.0 { back.1.saturating_sub(p.1) } else { 0 }
    };
    let (text, anchor_text) = (to_text(cursor), anchor.map(to_text));
    let lead = (lead(cursor, text), anchor.zip(anchor_text).map_or(0, |(a, t)| lead(a, t)));
    let in_head = (cursor.0 < shown.head, anchor.is_some_and(|a| a.0 < shown.head));
    crate::core::editor::TextPlace { doc, key: shown.key, cursor: text, anchor: anchor_text, in_head, lead }
}

/// The note pane holds the open document, when it holds another one: a load that changes the open
/// document reaches the held text as a change of the library (`Docs::loaded`).
pub(crate) fn hold_document(app: &mut App, cmds: &mut Commands) {
    // The document of the library, not the version that the user peeks at (FILES-45).
    let Some(path) = app.docs.files.current().cloned() else { return };
    if app.docs.writer.held().is_some_and(|(held, _)| held == path) {
        return;
    }
    let Some(text) = app.docs.files.text_of(&path) else { return };
    let text = text.trim_end_matches('\n').to_string();
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Hold { path, text }));
}

/// The tree keeps its selection in its rows and in its view, the delta keeps its scroll in
/// its rows, and the transcript freezes its rows while it has the keys and follows its
/// cursor.
fn fit_panes(app: &mut App, lay: &crate::core::ui::ScreenLayout) {
    if let Some(plan) = lay.pane(Focus::Tree).map(|area| crate::core::ui::tree_plan(app, area)).filter(|plan| !plan.rows.is_empty()) {
        app.docs.files.fit_tree(plan.rows.len(), usize::from(plan.body.height));
    }
    if let Some(plan) = lay.pane(Focus::Delta).map(|area| crate::core::ui::delta_plan(app, area)).filter(|plan| plan.shown.lines.is_some()) {
        app.docs.work.fit_delta(plan.max());
    }
    let chat = lay.pane(Focus::Claude).map(|area| crate::core::ui::chat_places(app, area));
    if let Some(body) = chat.and_then(|places| places.rows.map(|rows| rows.body)) {
        let (w, h, hold) = (usize::from(body.width), usize::from(body.height), crate::core::ui::transcript_holds(app));
        app.agent.view.release_rows();
        let live = crate::core::ui::transcript_live(app, crate::core::app::info::theme(app), w, app.now);
        let (rows, _) = app.agent.view.view_rows(&crate::core::app::info::key(app), w, hold, live);
        rows.prepare(app.agent.view.fit(rows.len(), h, hold), h);
    }
}

/// The view of write mode follows the cursor of the editor.
fn fit_editor(app: &mut App, lay: &crate::core::ui::ScreenLayout) {
    let Some(area) = lay.editor_area().filter(|_| app.sized) else { return };
    let plan = crate::core::ui::write_plan(app, area);
    app.docs.writer.view_mut().follow(plan.vrow, usize::from(plan.col.height), plan.shown.total);
}
