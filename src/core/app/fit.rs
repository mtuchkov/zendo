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

/// The width of the text column of the document on the screen.
pub fn text_width(app: &App) -> usize {
    let lay = crate::core::ui::layout(app);
    let area = lay.note_area().unwrap_or_else(|| lay.main());
    let read = app.docs.writer.mode() != Mode::Write && app.docs.writer.float().is_none();
    usize::from(if read { crate::core::ui::read_area(app, area).1.width } else { written(app).col.width })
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

/// The read view of the open document as the screen has it now: its rows for the keys and
/// the mouse. While the note pane does not show, the rows are the ones of the main area.
pub fn shown(app: &App) -> std::rc::Rc<crate::core::editor::Geometry> {
    let lay = crate::core::ui::layout(app);
    let area = lay.note_area().unwrap_or_else(|| lay.main());
    crate::core::ui::read_geometry(app, area).unwrap_or_default()
}

/// The rows of the read view in the note pane, which the model keeps: they follow the text of the
/// document, its head and the width, and only the blocks that changed render again (DOC-2, DOC-7,
/// DOC-8).
fn fit_document(app: &mut App, cmds: &mut Commands, area: Rect) -> Option<std::rc::Rc<crate::core::editor::Geometry>> {
    let note = crate::core::app::info::note(app)?;
    let width = usize::from(crate::core::ui::read_area(app, area).1.width);
    let (key, head) = crate::core::ui::read_key(app, note, width);
    if app.docs.writer.document().is_none_or(|d| d.geometry().key != key) {
        let src = crate::core::ui::doc_lines(app, note).iter().map(|line| (line.clone(), crate::text::markdown::Mark::None)).collect();
        let change = crate::core::editor::DocumentChange { key, path: note.path.clone(), src, width, head };
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Document(change)));
    }
    app.docs.writer.document().map(|d| std::rc::Rc::clone(d.geometry()))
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
    if let Some(area) = lay.note_area().filter(|_| app.sized && app.docs.writer.mode() != Mode::Write)
        && let Some(shown) = fit_document(app, cmds, area)
    {
        keep_text_place(app, cmds, &shown);
        let height = crate::core::ui::read_area(app, area).1.height;
        app.docs.writer.view_mut().fit(&shown.text, usize::from(height));
    }
    if app.docs.writer.mode() == Mode::Write {
        fit_editor(app, &lay);
    }
    fit_panes(app, &lay);
}

/// The read cursor is a place in the text (DOC-4): new rows of the same document, of another
/// width, put the cursor and the selection back on their places, unless the update moved them
/// itself; else the place follows the cursor. A new text keeps the line numbers of the places.
fn keep_text_place(app: &mut App, cmds: &mut Commands, shown: &crate::core::editor::Geometry) {
    use crate::core::app::cursor_map::{shown_to_source, source_to_shown};
    let Some(note) = crate::core::app::info::note(app) else { return };
    let doc = note.path.clone();
    let lines = crate::core::ui::doc_lines(app, note);
    let src: Vec<&str> = lines.iter().map(String::as_str).collect();
    let view = app.docs.writer.view();
    let (cursor, anchor) = (view.cursor(), view.anchor());
    let unmoved = |at: &&crate::core::editor::TextPlace| at.doc == doc && at.key != shown.key && at.shown == (cursor, anchor);
    let (msgs, at) = match view.at().filter(unmoved) {
        // The same place in the text, on the new rows.
        Some(at) => {
            let back = |p| source_to_shown(&shown.text, &shown.rows, &src, p);
            let cursor = if at.in_head.0 { cursor } else { back(at.cursor) };
            let anchor = if at.in_head.1 { anchor } else { at.anchor.map(back) };
            let put = crate::core::editor::read::Msg::PutBack { cursor, anchor };
            (vec![put], crate::core::editor::TextPlace { key: shown.key, shown: (cursor, anchor), ..at.clone() })
        }
        None => {
            let to_text = |p| shown_to_source(&shown.text, &shown.rows, &src, p);
            let place = crate::core::editor::TextPlace { doc, key: shown.key, cursor: to_text(cursor), anchor: anchor.map(to_text), shown: (cursor, anchor), in_head: (cursor.0 < shown.head, anchor.is_some_and(|a| a.0 < shown.head)) };
            (vec![], place)
        }
    };
    let msgs = msgs.into_iter().chain((view.at() != Some(&at)).then_some(crate::core::editor::read::Msg::Remember(at)));
    for msg in msgs.collect::<Vec<_>>() {
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(msg));
    }
}

/// The note pane holds the open document, when it holds another one: a load that changes the open
/// document reaches the held text as a change of the library (`Docs::loaded`).
fn hold_document(app: &mut App, cmds: &mut Commands) {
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
        let (w, hold) = (usize::from(body.width), crate::core::ui::transcript_holds(app));
        let live = crate::core::ui::transcript_live(app, crate::core::app::info::theme(app), w, app.now);
        let (rows, _) = app.agent.view.view_rows(&crate::core::app::info::key(app), w, hold, live);
        app.agent.view.fit(rows.lines.len(), usize::from(body.height), hold);
    }
}

/// The view of write mode follows the cursor of the editor.
fn fit_editor(app: &mut App, lay: &crate::core::ui::ScreenLayout) {
    let Some(area) = lay.editor_area().filter(|_| app.sized) else { return };
    let plan = crate::core::ui::write_plan(app, area);
    app.docs.writer.view_mut().follow(plan.vrow, usize::from(plan.col.height), plan.shown.r.lines.len());
}
