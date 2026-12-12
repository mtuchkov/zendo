//! The open of a document (DOC-9, DOC-12): one command reads it, parses and wraps it; the current
//! document stays on the screen until its answer comes.
use super::*;

/// Ask for the open `ticket` of `path`, at the width of the read view of the note pane, with the
/// rows of its screen at the place of the open.
pub(crate) fn open_document(app: &mut App, cmds: &mut Commands, ticket: u64, path: PathBuf, text: Option<String>) {
    crate::core::app::read::large::opens(app, cmds, &path);
    let (wrap, visible) = (wrap_of(app, &path), visible_of(app));
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Files(crate::core::app::FilesMsg::Asked { ticket, wrap }));
    cmds.files.push(Cmd::OpenDocument { ticket, path, text, wrap, visible });
}

/// The reader goes to `place` when the document that opens comes: its open renders the screen
/// there, also when it was asked for already (DOC-9).
pub(crate) fn when_open(app: &mut App, cmds: &mut Commands, place: crate::core::app::Place) {
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Files(crate::core::app::FilesMsg::WhenOpen(place)));
    let (now, opening) = (visible_of(app), app.docs.files().opening().cloned());
    for cmd in &mut cmds.files {
        if let Cmd::OpenDocument { path, visible, .. } = cmd
            && Some(&*path) == opening.as_ref()
        {
            *visible = now;
        }
    }
}

/// The screen of the read view of the note pane, at the source line of the place of the open: the
/// text of a place, else its row, which stands for a line of a document that opens; with the rows
/// of the screen above it, as the place puts the view.
fn visible_of(app: &App) -> crate::core::app::Visible {
    use crate::core::app::Place;
    let lay = crate::core::ui::layout(app, Pass::Front);
    let area = lay.note_area().unwrap_or_else(|| lay.main());
    let height = usize::from(crate::core::ui::read_area(app, area).1.height);
    let lead = crate::core::editor::JUMP_LEAD;
    let (line, lead) = match app.docs.files().place() {
        Some(Place::Line(line) | Place::LinkLine(line) | Place::Row(line) | Place::Step { line, .. } | Place::Name { line, .. }) => (*line, lead),
        Some(Place::At { scroll, row, text, .. }) => (text.map_or(*row, |(line, _)| line), row.saturating_sub(*scroll)),
        None => (0, 0),
    };
    crate::core::app::Visible { line, lead, height }
}

/// The width of the read view changed while a document opens: its open goes again at the new
/// width (DOC-14).
pub(crate) fn rewrap(app: &mut App, cmds: &mut Commands) {
    if let Some(path) = app.docs.files().opening().cloned() {
        let (wrap, at) = (wrap_of(app, &path), app.now.instant);
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Files(crate::core::app::FilesMsg::WrapOpen { wrap, at }));
    }
}

/// The wrap of `path` in the read view of the note pane now. The gutter of a code file needs the
/// number of its lines: the runtime counts them.
fn wrap_of(app: &App, path: &Path) -> crate::core::app::Wrap {
    let lay = crate::core::ui::layout(app, Pass::Front);
    let area = lay.note_area().unwrap_or_else(|| lay.main());
    if crate::core::ui::shows_code(path) {
        // A wider pane than the code width and the widest gutter changes no wrap.
        let width = crate::core::app::info::code_width(app);
        crate::core::app::Wrap::Code { columns: area.width.min(width.saturating_add(4 + 21)), width }
    } else {
        crate::core::app::Wrap::Prose(usize::from(crate::core::ui::column(area, crate::core::app::info::column_width(app)).width))
    }
}

/// The answer of the open `ticket`: when it is of the open of now, `path` is the current
/// document, its blocks are in the model, and the view goes to the place of the open.
pub(crate) fn document_opened(app: &mut App, cmds: &mut Commands, ticket: u64, path: PathBuf, read: Option<Box<Note>>, kept: Option<Box<crate::text::markdown::Kept>>) {
    if app.docs.files().opening() != Some(&path) {
        return;
    }
    let write = app.docs.files().writes_when_open();
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Files(crate::core::app::FilesMsg::Opened { ticket, path: path.clone(), read }));
    if app.docs.files().current() != Some(&path) || app.docs.files().opening().is_some() {
        return;
    }
    if let Some(kept) = kept {
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Blocks { path, kept }));
    }
    // The rows of the model come from the blocks before the place of the open needs them, at the
    // top of the view and with no render of a window: the screen at the place of the open is the
    // one that the open rendered, and the loop of the UI renders no block (DOC-9).
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::editor::read::Msg::ToTop));
    if app.docs.writer().mode() != Mode::Write {
        crate::core::app::fit::hold_document(app, cmds);
    }
    crate::core::app::fit::read_model(app, cmds);
    after_open(app, cmds);
    if write {
        crate::core::app::files::start_write(app, cmds, false);
    }
}

/// The open of `path` could not read its file, for the reason `why`: the file shows with no
/// text, the reason shows, and `i` starts no new note over it (FAIL-6, S71-21).
pub(crate) fn open_refused(app: &mut App, cmds: &mut Commands, ticket: u64, path: PathBuf, why: String) {
    if app.docs.files().opening() != Some(&path) {
        return;
    }
    document_opened(app, cmds, ticket, path.clone(), None, None);
    // A refusal of an earlier ticket of the open is old: the open of now still waits (B4B-284).
    if app.docs.files().opening().is_some() || app.docs.files().current() != Some(&path) {
        return;
    }
    let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Files(crate::core::app::FilesMsg::Refused { path, why: why.clone() }));
    crate::core::app::info::flash(app, format!("{name}: {why}"));
}

/// The document of the open shows: the tree follows it, the view and the work go to its top, the
/// chat follows the document, and the place of the open applies.
pub(crate) fn after_open(app: &mut App, cmds: &mut Commands) {
    // FILES-58: the tree shows the file, also when it was open before.
    crate::core::app::tree::follow_open_file(app, cmds);
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::editor::read::Msg::ToTop));
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Work(crate::core::app::WorkMsg::Top));
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::core::app::ViewMsg::Unpin));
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
    [GONE, NEVER].into_iter().for_each(|said| crate::core::app::info::unsay(app, no_line(line, said)));
}

/// The place of the open applies, when the document shows.
pub(crate) fn place_when_open(app: &mut App, cmds: &mut Commands) {
    // The place is in the open document: it waits while the float has the view, and while the
    // document opens (DOC-12); in a large document, until its scan counted its lines (A6W-92).
    let large = crate::core::app::read::large::lines(app);
    if (crate::core::app::info::note(app).is_none() && large.is_none()) || app.docs.writer().float().is_some() || app.docs.files().opening().is_some() {
        return;
    }
    let place = crate::core::app::docs_calls::files(app, cmds, crate::core::app::FilesMsg::TakePlace).into_iter().find_map(|e| if let Effect::Place(p) = e { Some(p) } else { None });
    match place {
        None => {}
        // A row of a large document is its line.
        Some(Place::Row(row)) if large.is_some() => crate::core::app::read::large::to(app, cmds, None, row),
        Some(Place::At { scroll, row, text, .. }) if large.is_some() => crate::core::app::read::large::to(app, cmds, Some(scroll), text.map_or(row, |(line, _)| line)),
        Some(Place::Name { line, .. }) if large.is_some() => crate::core::app::read::large::to(app, cmds, None, line),
        Some(Place::Name { line, column }) => to_name(app, cmds, line, column),
        Some(Place::Row(row)) => crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::editor::read::Msg::Jump(row))),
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
                crate::core::app::chip_keys::chip_msg(app, cmds, crate::core::app::side_info::input_slot(app), crate::core::chat_input::window::Msg::Show { label, lines: out.lines });
            }
        }
        Some(Place::At { scroll, row, col, text }) => {
            crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::editor::read::Msg::SetPlace { scroll, row, col }));
            // The key of the rows is a hash, almost never 0: the first rows of a known width put the
            // cursor on its place in the text.
            let place = text.zip(crate::core::app::info::note(app)).map(|(cursor, note)| crate::core::editor::TextPlace::at(note.path.clone(), 0, cursor));
            place.into_iter().for_each(|at| crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::editor::read::Msg::Remember(at))));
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
    let shown = crate::core::app::fit::shown(app, Pass::Front);
    let Some(note) = crate::core::app::info::note(app) else { return };
    let src = crate::core::ui::doc_lines(app, Pass::Front, note);
    let (row, col) = cursor_map::source_to_shown_in(&shown.text, &shown.rows, (&shown.code, &shown.note), &src[..], (line, column));
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::editor::read::Msg::Place { row, col }));
}

/// The reader goes to the row of the source line `line`, or to the last row with a message that
/// ends with `said` when the file has no such line. True when the line is in the file.
fn to_line(app: &mut App, cmds: &mut Commands, line: usize, said: &str) -> bool {
    let large = crate::core::app::read::large::lines(app);
    let shown = large.is_none().then(|| crate::core::app::fit::shown(app, Pass::Front));
    let there = line < large.or(shown.as_ref().map(|shown| shown.rows.len())).unwrap_or(0);
    if !there {
        crate::core::app::info::flash(app, no_line(line, said));
    }
    let Some(shown) = shown else {
        crate::core::app::read::large::to(app, cmds, None, line);
        return there;
    };
    let row = shown.rows.get(line).or(shown.rows.last()).copied().unwrap_or(0);
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::editor::read::Msg::Jump(row)));
    there
}
