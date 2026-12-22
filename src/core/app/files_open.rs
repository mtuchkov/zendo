//! The open of a document (DOC-9, DOC-12): one command reads it, parses and wraps it; the current
//! document stays on the screen until its answer comes.
use super::{
    App, CHAT_MARK, Cmd, Commands, Mode, Pass, Path, PathBuf, Place, StepOutput, cursor_map,
};
use crate::core::app::read::large;
use crate::core::app::{
    ViewMsg, Visible, chip_keys, delta, events, files, files_apply, fit, info, library, side_info,
    tree,
};
use crate::core::chat_input::window;
use crate::core::editor::{TextPlace, read};
use crate::core::shared::JUMP_LEAD;
use crate::core::{agent, app, docs, shared, ui};

/// Ask for the open `ticket` of `path`, at the width of the read view of the note pane, with the
/// rows of its screen at the place of the open.
pub(crate) fn open_document(
    app: &mut App,
    cmds: &mut Commands,
    ticket: u64,
    path: PathBuf,
    text: Option<String>,
) {
    large::opens(app, cmds, &path);
    let (wrap, visible) = (wrap_of(app, &path), visible_of(app));
    // The library asks for the open with its command, after the commands of the root (DOC-9).
    library::ask_open(app, cmds, (ticket, path, text), (wrap, visible));
}

/// The reader goes to `place` when the document that opens comes: its open renders the screen
/// there, also when it was asked for already (DOC-9).
pub(crate) fn when_open(app: &mut App, cmds: &mut Commands, place: shared::Place) {
    library::when_open(app, cmds, place);
    let (now, opening) = (visible_of(app), app.docs.library_view().opening.cloned());
    for cmd in &mut cmds.files {
        if let (Cmd::Docs(cmd), Some(opening)) = (cmd, &opening) {
            cmd.see_from(opening, now);
        }
    }
}

/// The screen of the read view of the note pane, at the source line of the place of the open: the
/// text of a place, else its row, which stands for a line of a document that opens; with the rows
/// of the screen above it, as the place puts the view.
fn visible_of(app: &App) -> Visible {
    use crate::core::shared::Place;
    let lay = ui::layout(app, Pass::Front);
    let area = lay.note_area().unwrap_or_else(|| lay.main());
    let height = usize::from(ui::read_area(app, area).1.height);
    let lead = JUMP_LEAD;
    let (line, lead) = match app.docs.library_view().place {
        Some(
            Place::Line(line)
            | Place::LinkLine(line)
            | Place::Row(line)
            | Place::Step { line, .. }
            | Place::Name { line, .. },
        ) => (*line, lead),
        Some(Place::At {
            scroll, row, text, ..
        }) => (
            text.map_or(*row, |(line, _)| line),
            row.saturating_sub(*scroll),
        ),
        None => (0, 0),
    };
    Visible {
        line,
        lead,
        height,
        margin: fit::margin(height),
    }
}

/// The width of the read view changed while a document opens: its open goes again at the new
/// width (DOC-14).
pub(crate) fn rewrap(app: &mut App, cmds: &mut Commands) {
    if let Some(path) = app.docs.library_view().opening.cloned() {
        let wrap = wrap_of(app, &path);
        library::wrap_open(app, cmds, wrap);
    }
}

/// The wrap of `path` in the read view of the note pane now. The gutter of a code file needs the
/// number of its lines: the runtime counts them.
fn wrap_of(app: &App, path: &Path) -> app::Wrap {
    let lay = ui::layout(app, Pass::Front);
    let area = lay.note_area().unwrap_or_else(|| lay.main());
    if ui::shows_code(path) {
        // A wider pane than the code width and the widest gutter changes no wrap.
        let width = info::code_width(app);
        app::Wrap::Code {
            columns: area.width.min(width.saturating_add(4 + 21)),
            width,
        }
    } else {
        app::Wrap::Prose(usize::from(ui::column(area, info::column_width(app)).width))
    }
}

/// The answer of the open of now came, as the library tells it: its document is the current one,
/// the editor has its blocks, and the view goes to the place of the open; with `write`, write mode
/// starts on a new file (DOC-9, FILES-19).
pub(crate) fn shown(app: &mut App, cmds: &mut Commands, write: bool) {
    // The rows of the model come from the blocks before the place of the open needs them, at the
    // top of the view and with no render of a window: the screen at the place of the open is the
    // one that the open rendered, and the loop of the UI renders no block (DOC-9).
    files_apply::docs_msg(app, cmds, docs::Msg::Reader(read::Msg::ToTop));
    if app.docs.writer().mode() != Mode::Write {
        fit::hold_document(app, cmds);
    }
    fit::read_model(app, cmds);
    after_open(app, cmds);
    if write {
        files::start_write(app, cmds, false);
    }
}

/// The document of the open shows: the tree follows it, the view and the work go to its top, the
/// chat follows the document, and the place of the open applies.
pub(crate) fn after_open(app: &mut App, cmds: &mut Commands) {
    // FILES-58: the tree shows the file, also when it was open before.
    tree::follow_open_file(app, cmds);
    files_apply::docs_msg(app, cmds, docs::Msg::Reader(read::Msg::ToTop));
    delta::top(app, cmds);
    events::agent_msg(app, cmds, agent::Msg::View(ViewMsg::Unpin));
    place_when_open(app, cmds);
}

/// The end of the message for the line of a step that the file has no more (INTER-15).
const GONE: &str = " anymore: ¯\\_(ツ)_/¯";

/// The end of the message for the line of a link that the file never had (LINK-10).
const NEVER: &str = ": it opens at its last line";

/// The words that the file has no line `line`, which end with `said`.
fn no_line(line: usize, said: &str) -> String {
    format!("the file has no line {}{said}", line + 1)
}

/// The status line no longer says that the file has no line `line`: a later scan of the large
/// document counted it, and the view went there (A6W-120).
pub(crate) fn unsay_no_line(app: &mut App, line: usize) {
    [GONE, NEVER]
        .into_iter()
        .for_each(|said| info::unsay(app, no_line(line, said)));
}

/// The place of the open applies, when the document shows.
pub(crate) fn place_when_open(app: &mut App, cmds: &mut Commands) {
    // The place is in the open document: it waits while the float has the view, and while the
    // document opens (the library keeps it, DOC-12); in a large document, until its scan counted
    // its lines (A6W-92).
    let large = large::lines(app);
    if (info::note_facts(app).is_none() && large.is_none()) || app.docs.writer().float().is_some() {
        return;
    }
    let place = library::take_place(app, cmds);
    match place {
        None => {}
        // A row of a large document is its line.
        Some(Place::Row(row)) if large.is_some() => large::to(app, cmds, None, row),
        Some(Place::At {
            scroll, row, text, ..
        }) if large.is_some() => {
            large::to(app, cmds, Some(scroll), text.map_or(row, |(line, _)| line))
        }
        Some(Place::Name { line, .. }) if large.is_some() => large::to(app, cmds, None, line),
        Some(Place::Name { line, column }) => to_name(app, cmds, line, column),
        Some(Place::Row(row)) => {
            files_apply::docs_msg(app, cmds, docs::Msg::Reader(read::Msg::Jump(row)))
        }
        // A line past the end of the file opens at the last line, and says so (INTER-15); a link
        // names a line that the file never had (LINK-10).
        Some(Place::Line(line)) => {
            to_line(app, cmds, line, GONE);
        }
        Some(Place::LinkLine(line)) => {
            to_line(app, cmds, line, NEVER);
        }
        // Past the end of the file, the chip window shows the output that the step kept, over the
        // file (INTER-15).
        Some(Place::Step { line, output }) => {
            let past = !to_line(app, cmds, line, GONE);
            if let Some(out) = output.filter(|_| past) {
                let label = step_label(&out);
                chip_keys::chip_msg(
                    app,
                    cmds,
                    side_info::input_slot(app),
                    window::Msg::Show {
                        label,
                        lines: out.lines,
                    },
                );
            }
        }
        Some(Place::At {
            scroll,
            row,
            col,
            text,
        }) => {
            files_apply::docs_msg(
                app,
                cmds,
                docs::Msg::Reader(read::Msg::SetPlace { scroll, row, col }),
            );
            // The key of the rows is a hash, almost never 0: the first rows of a known width put the
            // cursor on its place in the text.
            let place = text
                .zip(info::note_facts(app))
                .map(|(cursor, note)| TextPlace::at(note.path.to_path_buf(), 0, cursor));
            place.into_iter().for_each(|at| {
                files_apply::docs_msg(app, cmds, docs::Msg::Reader(read::Msg::Remember(at)))
            });
        }
    }
}

/// The label of the window that shows the output of a step: the chat mark, the whole title, and
/// the lines of the output (INTER-15, W2R-7).
fn step_label(out: &StepOutput) -> String {
    match out.lines.len() {
        1 => format!("{CHAT_MARK} {} · 1 line", out.title),
        n => format!("{CHAT_MARK} {} · {n} lines", out.title),
    }
}

/// The reader goes to the char `column` of the source line `line`, both from 0: the place of a
/// name that code navigation found (NAV-2).
fn to_name(app: &mut App, cmds: &mut Commands, line: usize, column: usize) {
    if !to_line(app, cmds, line, NEVER) {
        return;
    }
    let shown = fit::shown(app, Pass::Front);
    let Some(note) = info::note_facts(app) else {
        return;
    };
    let src = ui::doc_lines(app, Pass::Front, &note);
    let (row, col) = cursor_map::source_to_shown_in(
        &shown.text,
        &shown.rows,
        (&shown.code, &shown.note),
        &src[..],
        (line, column),
    );
    files_apply::docs_msg(app, cmds, docs::Msg::Reader(read::Msg::Place { row, col }));
}

/// The reader goes to the row of the source line `line`, or to the last row with a message that
/// ends with `said` when the file has no such line. True when the line is in the file.
fn to_line(app: &mut App, cmds: &mut Commands, line: usize, said: &str) -> bool {
    let large = large::lines(app);
    let shown = large.is_none().then(|| fit::shown(app, Pass::Front));
    let there = line
        < large
            .or(shown.as_ref().map(|shown| shown.rows.len()))
            .unwrap_or(0);
    if !there {
        info::flash(app, no_line(line, said));
    }
    let Some(shown) = shown else {
        large::to(app, cmds, None, line);
        return there;
    };
    let row = shown
        .rows
        .get(line)
        .or(shown.rows.last())
        .copied()
        .unwrap_or(0);
    files_apply::docs_msg(app, cmds, docs::Msg::Reader(read::Msg::Jump(row)));
    there
}

#[cfg(test)]
#[path = "files_open_tests.rs"]
mod tests;
