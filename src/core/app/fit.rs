//! The corrections that follow the geometry of the screen. They run at the end of each `update`,
//! with the same `layout` that the view draws into, so the model is correct before the draw
//! (LAYOUT-3).
use super::*;

/// Draw the screen at the time `at`, which the runtime reads for each frame (VIEW-2, VIEW-8),
/// with the cache of the view `decor`, which the runtime fills (DOC-3).
/// The result names the elements of the frame for the mouse: the runtime keeps them, and
/// the model holds no place of a frame (MOUSE-2). A frame of another size than the model
/// has stays empty: the message with the new size is on its way (LAYOUT-4).
pub fn draw(
    app: &App,
    f: &mut ratatui::Frame,
    at: At,
    decor: &crate::text::decor::Decor,
) -> Vec<(Rect, Target)> {
    if f.area().as_size() != app.screen {
        return Vec::new();
    }
    // The screen: its editor is the note pane. With a float open it is the screen behind the
    // float, without the float and its mouse selection, and the float is the pass in front. The
    // view changes nothing: each pass reads the editor that it draws (VIEW-1, FLOAT-8).
    let screen = crate::core::ui::draw(f, app, at, Pass::Screen, decor);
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
    app.side
        .update(crate::core::side::Msg::Follow(overlays::sides_now(app)));
    // The heads of the notes that the fit and the draw lay take the rows of their recaps.
    crate::core::app::work::lay_recaps(app, cmds);
    // The screen is corrected with the note pane as its editor, also behind a float (FLOAT-8).
    fit_screen(app, cmds, Pass::Screen);
    if app.docs.writer().float().is_some() {
        // The float stands over the note pane of the screen behind it (FLOAT-8).
        let rect = crate::core::ui::float_rect(app, &crate::core::ui::layout(app, Pass::Screen));
        app.docs.update(
            crate::core::docs::Msg::Editor(crate::core::editor::Msg::FloatRect(rect)),
            app.now,
        );
        fit_write(
            app,
            cmds,
            Pass::Front,
            &crate::core::ui::layout(app, Pass::Front),
        );
    }
    // The button of a key follows the focus and the mode of the screen in front, also with a
    // float open (REKEY-30).
    rekey::rekey_msg(app, cmds, crate::core::rekey::Msg::Follow(active(app)));
    crate::core::app::find::fit_preview(app, cmds);
    crate::core::app::files_open::rewrap(app, cmds);
    crate::core::app::read::large::fit(app, cmds);
}

/// The active panel for the key button: the pane in focus, the mode of the screen in front, and
/// the top overlay (REKEY-30).
pub(super) fn active(app: &App) -> rekey::Active {
    (app.focus, app.docs.writer().mode(), app.overlays.top())
}

/// The rows of the main area: the keys that move by a page take them.
pub(crate) fn view_height(app: &App) -> usize {
    usize::from(crate::core::ui::layout(app, Pass::Front).main().height)
}

/// The panes on the screen, left to right.
pub(crate) fn visible(app: &App) -> Vec<Focus> {
    crate::core::ui::layout(app, Pass::Front)
        .panes()
        .iter()
        .map(|(pane, _)| *pane)
        .collect()
}

/// The width of the text of the chat input, for the moves up and down in it.
pub(crate) fn input_width(app: &App) -> usize {
    let chat = crate::core::ui::layout(app, Pass::Front)
        .pane(Focus::Claude)
        .map(|area| crate::core::ui::chat_places(app, area));
    chat.and_then(|places| places.rows)
        .map_or(40, |rows| rows.in_w)
}

/// Write mode of the editor as the screen has it now: its rows for the keys and the mouse.
pub(crate) fn written(app: &App, pass: Pass) -> crate::core::ui::WritePlan {
    let lay = crate::core::ui::layout(app, pass);
    crate::core::ui::write_plan(app, pass, lay.editor_area().unwrap_or_else(|| lay.main()))
}

#[path = "fit_chat.rs"]
mod chat;
#[path = "fit_model.rs"]
mod model;
#[path = "fit_place.rs"]
mod place;
pub(crate) use chat::{fit_shown, pane_height};
pub(crate) use model::hold_document;
use place::keep_text_place;

/// Before a move of the cursor by `by` rows, the rows that it reaches are current, with half of the
/// margin around them, so that the move counts the rows of the whole render; the model makes them
/// current with the margin after them and a screen before them (DOC-25). In write mode the cursor is on the screen: the rows that it
/// reaches are the screen moved by `by`.
pub(crate) fn reach(app: &mut App, cmds: &mut Commands, by: isize) {
    let rows = |(lo, hi): (usize, usize), h: usize| {
        (
            lo.saturating_sub(margin(h) / 2)..hi.saturating_add(margin(h) / 2),
            lo.saturating_sub(h)..hi.saturating_add(margin(h)),
        )
    };
    let scroll = app.docs.writer().view().scroll();
    if app.docs.writer().mode() == Mode::Write {
        let h = usize::from(written_column(app, Pass::Front).height);
        let (check, rows) = rows(
            (
                scroll.saturating_add_signed(by),
                (scroll + h).saturating_add_signed(by),
            ),
            h,
        );
        model::written_rows_current(app, cmds, Pass::Front, check, rows);
        return;
    }
    let Some(area) = crate::core::ui::layout(app, Pass::Front)
        .note_area()
        .filter(|_| app.sized)
    else {
        return;
    };
    let h = usize::from(crate::core::ui::read_area(app, area).1.height);
    let (check, rows) = rows(reached(app, by, h), h);
    if let Some(shown) = model::read_rows_current(app, cmds, Pass::Front, area, check, rows) {
        keep_text_place(app, cmds, Pass::Front, &shown);
        reader(
            app,
            Pass::Front,
            crate::core::editor::read::Msg::Fit {
                rows: shown,
                height: h,
            },
        );
    }
}

/// Read mode: the rows that a move of the cursor by `by` rows reaches, in the rows of the model. A
/// move to or past an end reaches the screen of `height` rows at that end, and the last screen
/// reaches the end of the rows as they render, so that `G` and `g` make the last or the first
/// screen current before they move, as page keys to the end do (C5).
fn reached(app: &App, by: isize, height: usize) -> (usize, usize) {
    let to = app.docs.writer().view().row().saturating_add_signed(by);
    let last = app.docs.writer().document().map_or(usize::MAX, |d| {
        (d.head_rows() + d.kept().totals().0).saturating_sub(1)
    });
    match to {
        0 => (0, height),
        // The rows of the blocks at the end can grow as they render: the render goes on to the end.
        to if to >= last => (last.saturating_sub(height), usize::MAX),
        to => (to, to + 1),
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
pub(crate) fn written_column(app: &App, pass: Pass) -> Rect {
    let lay = crate::core::ui::layout(app, pass);
    crate::core::ui::write_columns(app, pass, lay.editor_area().unwrap_or_else(|| lay.main())).1
}

/// The width of the text column of the document on the screen.
pub fn text_width(app: &App) -> usize {
    let lay = crate::core::ui::layout(app, Pass::Front);
    let area = lay.note_area().unwrap_or_else(|| lay.main());
    let read = app.docs.writer().mode() != Mode::Write && app.docs.writer().float().is_none();
    usize::from(if read {
        crate::core::ui::read_area(app, area).1.width
    } else {
        written_column(app, Pass::Front).width
    })
}

/// The words of the document on the screen, its word limit, and the row of the word after
/// the limit.
pub(crate) fn words(app: &App) -> (usize, usize, Option<usize>) {
    if app.docs.writer().mode() == Mode::Write {
        let plan = written(app, Pass::Front);
        return (plan.word_count, plan.word_limit, plan.over_limit);
    }
    // The read view counts them from the blocks of the model (DOC-10).
    let lay = crate::core::ui::layout(app, Pass::Front);
    let plan = crate::core::ui::read_plan(
        app,
        Pass::Front,
        lay.note_area().unwrap_or_else(|| lay.main()),
    );
    (plan.word_count, plan.word_limit, plan.over_limit)
}

/// The rows of the read view of the open document in the model, made now for the text, the head
/// and the width of read mode up to the screen and the margin (DOC-10): a switch from write mode
/// renders no whole document. While the note pane does not show, they are made for the main area,
/// the size that `shown` reads (DOC-9, BUDGET-1).
pub(crate) fn read_model(
    app: &mut App,
    cmds: &mut Commands,
) -> std::rc::Rc<crate::core::editor::Geometry> {
    let lay = crate::core::ui::layout(app, Pass::Front);
    let area = app
        .sized
        .then(|| lay.note_area().unwrap_or_else(|| lay.main()));
    area.and_then(|area| model::fit_document(app, cmds, Pass::Front, area))
        .unwrap_or_else(|| shown(app, Pass::Front))
}

/// The read view of the open document as the screen has it now: its rows for the keys and
/// the mouse. While the note pane does not show, the rows are the ones of the main area; before the
/// model has them, none.
pub fn shown(app: &App, pass: Pass) -> std::rc::Rc<crate::core::editor::Geometry> {
    let lay = crate::core::ui::layout(app, pass);
    let area = lay.note_area().unwrap_or_else(|| lay.main());
    crate::core::ui::read_geometry(app, pass, area).unwrap_or_default()
}

fn fit_screen(app: &mut App, cmds: &mut Commands, pass: Pass) {
    // FILES-58: while the tree shows, it shows the open document, whatever changed it.
    if app.state.tree {
        crate::core::app::tree::follow_current(app, cmds);
    }
    crate::core::app::work::review::drop_old_review(app, cmds);
    // The focus stays on a pane that is on the screen; the panes can depend on the focus.
    let visible: Vec<Focus> = crate::core::ui::layout(app, pass)
        .panes()
        .iter()
        .map(|(pane, _)| *pane)
        .collect();
    if !visible.is_empty() {
        crate::core::app::input::keep_focus_in(app, &visible);
    }
    let lay = crate::core::ui::layout(app, pass);
    // The terminals have the size of their areas (TERM-40), once the size of the screen is
    // known: a terminal does not start in a size that the screen does not have.
    let (rows, cols) = lay.terminal_size();
    let pane = lay
        .pane(Focus::Claude)
        .map(|area| crate::core::ui::chat_places(app, area).terminal);
    if app.sized {
        crate::core::app::events::agent_msg(
            app,
            cmds,
            crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::Resize { rows, cols }),
        );
        pane.into_iter().for_each(|terminal| {
            crate::core::app::events::agent_msg(
                app,
                cmds,
                crate::core::agent::Msg::TermIo(crate::core::terms_io::Msg::ResizePane {
                    rows: terminal.height,
                    cols: terminal.width,
                }),
            )
        });
    }
    // Read mode: the note pane holds the open document (DOC-1).
    if app.docs.writer().seen(pass).mode() != Mode::Write {
        hold_document(app, cmds);
    }
    // A note pane that does not show keeps the rows of its window: no reader renders them whole.
    if lay.note_area().is_none() && app.sized && app.docs.writer().seen(pass).mode() != Mode::Write
    {
        model::fit_hidden(app, cmds, pass, lay.main());
    }
    // The cursor of the reader stays in the text, and the view follows it, with a margin.
    // The blocks of the window that the view follows to are current before the draw (DOC-25).
    if let Some(area) = lay
        .note_area()
        .filter(|_| app.sized && app.docs.writer().seen(pass).mode() != Mode::Write)
        && let Some(mut shown) = model::fit_document(app, cmds, pass, area)
    {
        let height = crate::core::ui::read_area(app, area).1.height;
        for _ in 0..FITS {
            keep_text_place(app, cmds, pass, &shown);
            // The next rows take the ones that stay from these, with no copy when none holds them:
            // the message takes them with it.
            reader(
                app,
                pass,
                crate::core::editor::read::Msg::Fit {
                    rows: std::mem::take(&mut shown),
                    height: usize::from(height),
                },
            );
            match model::fit_read_window(app, cmds, pass, area) {
                Some(more) => shown = more,
                None => break,
            }
        }
    }
    // The model takes the text of the editor first: the view of write mode draws from it. The
    // blocks of the window that the view follows to are current before the draw (DOC-25).
    if app.docs.writer().seen(pass).mode() == Mode::Write {
        fit_write(app, cmds, pass, &lay);
    }
    fit_panes(app, pass, &lay);
}

/// Write mode of the editor of the pass, the note pane or the float: the model takes the text of
/// the editor first, with the live block of the cursor line; the view of write mode draws from
/// it. The blocks of the window that the view follows to are current before the draw (DOC-25).
fn fit_write(app: &mut App, cmds: &mut Commands, pass: Pass, lay: &crate::core::ui::ScreenLayout) {
    model::fit_written(app, cmds, pass);
    fit_editor(app, pass, lay);
    for _ in 0..FITS {
        if !model::fit_window(app, cmds, pass) {
            break;
        }
        fit_editor(app, pass, lay);
    }
}

/// The tree keeps its selection in its rows and in its view, the delta keeps its scroll in
/// its rows, and the transcript freezes its rows while it has the keys and follows its
/// cursor.
fn fit_panes(app: &mut App, pass: Pass, lay: &crate::core::ui::ScreenLayout) {
    if let Some(plan) = lay
        .pane(Focus::Tree)
        .map(|area| crate::core::ui::tree_plan(app, area))
        .filter(|plan| !plan.rows.is_empty())
    {
        crate::core::app::tree::fit(app, plan.rows.len(), usize::from(plan.body.height));
    }
    // The rows of the last diff that came (VIEW-7): `update` makes no diff (ASYNC-4).
    if let Some(plan) = lay
        .pane(Focus::Delta)
        .map(|area| crate::core::ui::delta_plan(app, area))
        .filter(|plan| plan.rows.is_some())
    {
        crate::core::app::delta::fit(app, plan.max());
    }
    chat::fit_chat(app, pass, lay);
}

/// A correction of the read view of the pass: it tells nothing.
pub(super) fn reader(app: &mut App, pass: Pass, msg: crate::core::editor::read::Msg) {
    app.docs
        .update(crate::core::docs::Msg::Reader(of_pass(pass, msg)), app.now);
}

/// The message for the view of the pass: the one of the screen goes to the note pane, also while
/// a float is open (FLOAT-8).
pub(super) fn of_pass(
    pass: Pass,
    msg: crate::core::editor::read::Msg,
) -> crate::core::editor::read::Msg {
    match pass {
        Pass::Screen => crate::core::editor::read::Msg::Screen(Box::new(msg)),
        Pass::Front => msg,
    }
}

/// The view of write mode follows the cursor of the editor.
fn fit_editor(app: &mut App, pass: Pass, lay: &crate::core::ui::ScreenLayout) {
    let Some(area) = lay.editor_area().filter(|_| app.sized) else {
        return;
    };
    let plan = crate::core::ui::write_plan(app, pass, area);
    reader(
        app,
        pass,
        crate::core::editor::read::Msg::Follow {
            vrow: plan.vrow,
            height: usize::from(plan.col.height),
            total: plan.shown.total,
        },
    );
}
