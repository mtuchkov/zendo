//! The open of a document (DOC-9, DOC-12): one command reads it, parses and wraps it; the current
//! document stays on the screen until its answer comes.
use super::*;

/// Ask for the open `ticket` of `path`, at the width of the read view of the note pane.
pub(crate) fn open_document(app: &mut App, cmds: &mut Commands, ticket: u64, path: PathBuf, text: Option<String>) {
    let wrap = wrap_of(app, &path);
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Files(crate::core::app::FilesMsg::Asked { ticket, wrap }));
    cmds.files.push(Cmd::OpenDocument { ticket, path, text, wrap });
}

/// The width of the read view changed while a document opens: its open goes again at the new
/// width (DOC-14).
pub(crate) fn rewrap(app: &mut App, cmds: &mut Commands) {
    if let Some(path) = app.docs.files.opening().cloned() {
        let (wrap, at) = (wrap_of(app, &path), app.now.instant);
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Files(crate::core::app::FilesMsg::WrapOpen { wrap, at }));
    }
}

/// The wrap of `path` in the read view of the note pane now. The gutter of a code file needs the
/// number of its lines: the runtime counts them.
fn wrap_of(app: &App, path: &Path) -> crate::core::app::Wrap {
    let lay = crate::core::ui::layout(app);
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
    if app.docs.files.opening() != Some(&path) {
        return;
    }
    let write = app.docs.files.writes_when_open();
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Files(crate::core::app::FilesMsg::Opened { ticket, path: path.clone(), read }));
    if app.docs.files.current() != Some(&path) || app.docs.files.opening().is_some() {
        return;
    }
    if let Some(kept) = kept {
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Blocks { path, kept }));
    }
    // The rows of the model come from the blocks before the place of the open needs them: the
    // loop of the UI renders none (DOC-9).
    crate::core::app::fit::fit(app, cmds);
    after_open(app, cmds);
    if write {
        crate::core::app::files::start_write(app, cmds, false);
    }
}

/// The document of the open shows: the tree follows it, the view and the work go to its top, the
/// chat follows the document, and the place of the open applies.
pub(crate) fn after_open(app: &mut App, cmds: &mut Commands) {
    // FILES-58: the tree shows the file, also when it was open before.
    crate::core::app::tree::follow_open_file(app, cmds);
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::editor::read::Msg::ToTop));
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Work(crate::core::app::WorkMsg::Top));
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::core::app::ViewMsg::Unpin));
    crate::core::app::files::place_when_open(app, cmds);
}
