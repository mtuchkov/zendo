//! The corrections that follow the geometry of the screen. They run at the end of each `update`,
//! with the same `layout` that the view draws into, so the model is correct before the draw
//! (LAYOUT-3).
use super::*;

/// Draw the screen at the time `at`, which the runtime reads for each frame (VIEW-2, VIEW-8).
/// The result names the elements of the frame for the mouse: the runtime keeps them, and
/// the model holds no place of a frame (MOUSE-2). A frame of another size than the model
/// has stays empty: the message with the new size is on its way (LAYOUT-4).
pub fn draw(app: &App, f: &mut ratatui::Frame, at: At) -> Vec<(Rect, Target)> {
    if f.area().as_size() != app.screen {
        return Vec::new();
    }
    // The screen: its editor is the note pane. With a float open it is the screen behind the
    // float, without the float and its mouse selection, and the float is the pass in front. The
    // view changes nothing: each pass reads the editor that it draws (VIEW-1, FLOAT-8).
    let screen = crate::core::ui::draw(f, app, at, Pass::Screen);
    if app.docs.writer().float().is_none() {
        return screen.hits();
    }
    crate::core::ui::draw_over(f, app, screen).hits()
}

/// Correct the model for the screen as it is now. With a float open, the screen behind it
/// has a state of its own, which gets the same corrections.
pub fn fit(app: &mut App, cmds: &mut Commands) {
    // A test changes the model with no message: the stack follows it before the draw.
    let open = overlays::open_now(app);
    app.overlays.update(overlays::Msg::Follow(open.to_vec()));
    app.side.update(crate::core::side::Msg::Follow(overlays::sides_now(app)));
    // The screen is corrected with the note pane as its editor, also behind a float (FLOAT-8).
    fit_screen(app, cmds, Pass::Screen);
    if app.docs.writer().float().is_some() {
        // The float stands over the note pane of the screen behind it (FLOAT-8).
        let rect = crate::core::ui::float_rect(app, &crate::core::ui::layout(app, Pass::Screen));
        app.docs.update(crate::core::docs::Msg::Editor(crate::core::editor::Msg::FloatRect(rect)));
        fit_editor(app, Pass::Front, &crate::core::ui::layout(app, Pass::Front));
    }
    // The button of a key follows the focus and the mode of the screen in front, also with a
    // float open (REKEY-30).
    app.rekey.update(rekey::Msg::Follow((app.focus, app.docs.writer().mode(), app.overlays.top())));
    crate::core::app::find::fit_preview(app, cmds);
    crate::core::app::files_open::rewrap(app, cmds);
}

/// The rows of the main area: the keys that move by a page take them.
pub(crate) fn view_height(app: &App) -> usize {
    usize::from(crate::core::ui::layout(app, Pass::Front).main().height)
}

/// The panes on the screen, left to right.
pub(crate) fn visible(app: &App) -> Vec<Focus> {
    crate::core::ui::layout(app, Pass::Front).panes().iter().map(|(pane, _)| *pane).collect()
}

/// The width of the text of the chat input, for the moves up and down in it.
pub(crate) fn input_width(app: &App) -> usize {
    let chat = crate::core::ui::layout(app, Pass::Front).pane(Focus::Claude).map(|area| crate::core::ui::chat_places(app, area));
    chat.and_then(|places| places.rows).map_or(40, |rows| rows.in_w)
}

/// Write mode of the editor as the screen has it now: its rows for the keys and the mouse.
pub(crate) fn written(app: &App, pass: Pass) -> crate::core::ui::WritePlan {
    let lay = crate::core::ui::layout(app, pass);
    crate::core::ui::write_plan(app, pass, lay.editor_area().unwrap_or_else(|| lay.main()))
}

#[path = "fit_model.rs"]
mod model;
#[path = "fit_place.rs"]
mod place;
use place::keep_text_place;
pub(crate) use model::hold_document;

/// Before a move of the cursor by `by` rows, the rows that it reaches are current, with half of the
/// margin around them, so that the move counts the rows of the whole render; the model makes them
/// current with the margin after them and a screen before them (DOC-25). In write mode the cursor is on the screen: the rows that it
/// reaches are the screen moved by `by`.
pub(crate) fn reach(app: &mut App, cmds: &mut Commands, by: isize) {
    let rows = |(lo, hi): (usize, usize), h: usize| (lo.saturating_sub(margin(h) / 2)..hi.saturating_add(margin(h) / 2), lo.saturating_sub(h)..hi.saturating_add(margin(h)));
    let scroll = app.docs.writer().view().scroll();
    if app.docs.writer().mode() == Mode::Write {
        let h = usize::from(written_column(app, Pass::Front).height);
        let (check, rows) = rows((scroll.saturating_add_signed(by), (scroll + h).saturating_add_signed(by)), h);
        model::written_rows_current(app, cmds, Pass::Front, check, rows);
        return;
    }
    let Some(area) = crate::core::ui::layout(app, Pass::Front).note_area().filter(|_| app.sized) else { return };
    let h = usize::from(crate::core::ui::read_area(app, area).1.height);
    let to = app.docs.writer().view().row().saturating_add_signed(by);
    let (check, rows) = rows((to, to + 1), h);
    if let Some(shown) = model::read_rows_current(app, cmds, Pass::Front, area, check, rows) {
        keep_text_place(app, cmds, Pass::Front, &shown);
        reader(app, Pass::Front, crate::core::editor::read::Msg::Fit { rows: shown, height: h });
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
fn written_column(app: &App, pass: Pass) -> Rect {
    let lay = crate::core::ui::layout(app, pass);
    crate::core::ui::write_columns(app, pass, lay.editor_area().unwrap_or_else(|| lay.main())).1
}

/// The width of the text column of the document on the screen.
pub fn text_width(app: &App) -> usize {
    let lay = crate::core::ui::layout(app, Pass::Front);
    let area = lay.note_area().unwrap_or_else(|| lay.main());
    let read = app.docs.writer().mode() != Mode::Write && app.docs.writer().float().is_none();
    usize::from(if read { crate::core::ui::read_area(app, area).1.width } else { written_column(app, Pass::Front).width })
}

/// The words of the document on the screen, its word limit, and the row of the word after
/// the limit.
pub(crate) fn words(app: &App) -> (usize, usize, Option<usize>) {
    if app.docs.writer().mode() == Mode::Write {
        let plan = written(app, Pass::Front);
        return (plan.word_count, plan.word_limit, plan.over_limit);
    }
    let limit = crate::core::app::info::note(app).map_or(crate::core::app::DEFAULT_WORDS, |n| crate::core::app::info::word_limit_for(app, &n.path));
    let words = shown(app, Pass::Front).words.clone();
    (words.iter().sum(), limit, crate::core::ui::over_limit(&words, limit))
}

/// The rows of the read view of the open document in the model, made now for the text, the head
/// and the width of read mode up to the screen and the margin (DOC-10): a switch from write mode
/// renders no whole document. While the note pane does not show, they are made for the main area,
/// the size that `shown` reads (DOC-9, BUDGET-1).
pub(crate) fn read_model(app: &mut App, cmds: &mut Commands) -> std::rc::Rc<crate::core::editor::Geometry> {
    let lay = crate::core::ui::layout(app, Pass::Front);
    let area = app.sized.then(|| lay.note_area().unwrap_or_else(|| lay.main()));
    area.and_then(|area| model::fit_document(app, cmds, Pass::Front, area)).unwrap_or_else(|| shown(app, Pass::Front))
}

/// The read view of the open document as the screen has it now: its rows for the keys and
/// the mouse. While the note pane does not show, the rows are the ones of the main area.
pub fn shown(app: &App, pass: Pass) -> std::rc::Rc<crate::core::editor::Geometry> {
    let lay = crate::core::ui::layout(app, pass);
    let area = lay.note_area().unwrap_or_else(|| lay.main());
    crate::core::ui::read_geometry(app, pass, area).unwrap_or_default()
}

fn fit_screen(app: &mut App, cmds: &mut Commands, pass: Pass) {
    // FILES-58: while the tree shows, it shows the open document, whatever changed it.
    if app.state.tree {
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Tree(TreeMsg::FollowCurrent));
    }
    crate::core::work::review::drop_old_review(app, cmds);
    // The focus stays on a pane that is on the screen; the panes can depend on the focus.
    let visible: Vec<Focus> = crate::core::ui::layout(app, pass).panes().iter().map(|(pane, _)| *pane).collect();
    if !visible.is_empty() {
        crate::core::app::input::keep_focus_in(app, &visible);
    }
    let lay = crate::core::ui::layout(app, pass);
    // The terminals have the size of their areas (TERM-40), once the size of the screen is
    // known: a terminal does not start in a size that the screen does not have.
    let (rows, cols) = lay.terminal_size();
    let pane = lay.pane(Focus::Claude).map(|area| crate::core::ui::chat_places(app, area).terminal);
    if app.sized {
        crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::Resize { rows, cols }));
        pane.into_iter().for_each(|terminal| crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::ResizePane { rows: terminal.height, cols: terminal.width })));
    }
    // Read mode: the note pane holds the open document (DOC-1).
    if app.docs.writer().seen(pass).mode() != Mode::Write {
        hold_document(app, cmds);
    }
    // A note pane that does not show keeps the rows of its window: no reader renders them whole.
    if lay.note_area().is_none() && app.sized && app.docs.writer().seen(pass).mode() != Mode::Write {
        model::fit_hidden(app, cmds, pass, lay.main());
    }
    // The cursor of the reader stays in the text, and the view follows it, with a margin.
    // The blocks of the window that the view follows to are current before the draw (DOC-25).
    if let Some(area) = lay.note_area().filter(|_| app.sized && app.docs.writer().seen(pass).mode() != Mode::Write)
        && let Some(mut shown) = model::fit_document(app, cmds, pass, area)
    {
        let height = crate::core::ui::read_area(app, area).1.height;
        for _ in 0..FITS {
            keep_text_place(app, cmds, pass, &shown);
            // The next rows take the ones that stay from these, with no copy when none holds them:
            // the message takes them with it.
            reader(app, pass, crate::core::editor::read::Msg::Fit { rows: std::mem::take(&mut shown), height: usize::from(height) });
            match model::fit_read_window(app, cmds, pass, area) {
                Some(more) => shown = more,
                None => break,
            }
        }
    }
    // The model takes the text of the editor first: the view of write mode draws from it. The
    // blocks of the window that the view follows to are current before the draw (DOC-25).
    if app.docs.writer().seen(pass).mode() == Mode::Write {
        model::fit_written(app, cmds, pass);
        fit_editor(app, pass, &lay);
        for _ in 0..FITS {
            if !model::fit_window(app, cmds, pass) {
                break;
            }
            fit_editor(app, pass, &lay);
        }
    }
    fit_panes(app, pass, &lay);
}

/// The tree keeps its selection in its rows and in its view, the delta keeps its scroll in
/// its rows, and the transcript freezes its rows while it has the keys and follows its
/// cursor.
fn fit_panes(app: &mut App, pass: Pass, lay: &crate::core::ui::ScreenLayout) {
    if let Some(plan) = lay.pane(Focus::Tree).map(|area| crate::core::ui::tree_plan(app, area)).filter(|plan| !plan.rows.is_empty()) {
        app.docs.update(crate::core::docs::Msg::Tree(TreeMsg::Fit { rows: plan.rows.len(), height: usize::from(plan.body.height) }));
    }
    if let Some(plan) = lay.pane(Focus::Delta).map(|area| crate::core::ui::delta_plan(app, pass, area)).filter(|plan| plan.shown.lines.is_some()) {
        app.docs.update(crate::core::docs::Msg::Work(WorkMsg::Fit(plan.max())));
    }
    let chat = lay.pane(Focus::Claude).map(|area| crate::core::ui::chat_places(app, area));
    if let Some(body) = chat.and_then(|places| places.rows.map(|rows| rows.body)) {
        let (w, h, hold) = (usize::from(body.width), usize::from(body.height), crate::core::ui::transcript_holds(app));
        app.agent.update(crate::core::agent::Msg::View(ViewMsg::BeforeFit { hold }), app.now.instant);
        let live = crate::core::app::chat_view::msg::Live(crate::core::ui::transcript_live(app, pass, crate::core::app::info::theme(app), w, app.now));
        app.agent.update(crate::core::agent::Msg::View(ViewMsg::Fit { key: crate::core::app::info::key(app), width: w, height: h, hold, live }), app.now.instant);
        fit_laid(app, &crate::core::app::info::key(app), (w, h), hold);
    }
}

/// The laid rows of the thread of the chat in its model follow the width of the pane, a part of
/// its guessed items is counted, and the items of the window and of a screen around it are laid
/// (MODEL-7). The view does not draw from them yet.
fn fit_laid(app: &mut App, key: &str, (w, h): (usize, usize), hold: bool) {
    use crate::core::transcript::{Msg, laid};
    let send = |app: &mut App, msg| drop(app.agent.update(crate::core::agent::Msg::Transcript(msg), app.now.instant));
    send(app, Msg::Fit { key: key.to_string(), width: w });
    for _ in 0..laid::settles(h) {
        let Some(rows) = app.agent.threads().get(key).map(|t| t.laid()) else { return };
        let (moves, start) = (rows.moves(), app.agent.view().start(rows.rows(), h, hold));
        send(app, Msg::Settle { key: key.to_string(), rows: laid::around(start, h) });
        if app.agent.threads().get(key).is_none_or(|t| t.laid().moves() == moves) {
            return;
        }
    }
}

/// A correction of the read view of the pass: it tells nothing.
pub(super) fn reader(app: &mut App, pass: Pass, msg: crate::core::editor::read::Msg) {
    app.docs.update(crate::core::docs::Msg::Reader(of_pass(pass, msg)));
}

/// The message for the view of the pass: the one of the screen goes to the note pane, also while
/// a float is open (FLOAT-8).
pub(super) fn of_pass(pass: Pass, msg: crate::core::editor::read::Msg) -> crate::core::editor::read::Msg {
    match pass {
        Pass::Screen => crate::core::editor::read::Msg::Screen(Box::new(msg)),
        Pass::Front => msg,
    }
}

/// The view of write mode follows the cursor of the editor.
fn fit_editor(app: &mut App, pass: Pass, lay: &crate::core::ui::ScreenLayout) {
    let Some(area) = lay.editor_area().filter(|_| app.sized) else { return };
    let plan = crate::core::ui::write_plan(app, pass, area);
    reader(app, pass, crate::core::editor::read::Msg::Follow { vrow: plan.vrow, height: usize::from(plan.col.height), total: plan.shown.total });
}
