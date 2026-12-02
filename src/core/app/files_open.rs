//! The open of a document (DOC-9, DOC-12): one command reads it, parses and wraps it; the current
//! document stays on the screen until its answer comes.
use super::*;

/// Ask for the open `ticket` of `path`, at the width of the read view of the note pane.
pub(crate) fn open_document(app: &mut App, cmds: &mut Commands, ticket: u64, path: PathBuf, text: Option<String>) {
    let lay = crate::core::ui::layout(app);
    let area = lay.note_area().unwrap_or_else(|| lay.main());
    let code = crate::core::ui::shows_code(&path);
    let width = if code {
        let lines = text.as_deref().map_or(1, |t| t.lines().count());
        crate::core::ui::code_column(area, crate::core::app::info::code_width(app), lines).1.width
    } else {
        crate::core::ui::column(area, crate::core::app::info::column_width(app)).width
    };
    cmds.files.push(Cmd::OpenDocument { ticket, path, text, width: usize::from(width), code });
}

/// The answer of the open `ticket`: when it is of the open of now, `path` is the current
/// document, its blocks are in the model, and the view goes to the place of the open.
pub(crate) fn document_opened(app: &mut App, cmds: &mut Commands, ticket: u64, path: PathBuf, text: Option<String>, kept: Option<Box<crate::text::markdown::Kept>>) {
    if app.docs.files.opening() != Some(&path) {
        return;
    }
    let (at, write) = (app.now.local, app.docs.files.writes_when_open());
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Files(crate::core::app::FilesMsg::Opened { ticket, path: path.clone(), text, at }));
    if app.docs.files.current() != Some(&path) || app.docs.files.opening().is_some() {
        return;
    }
    if let Some(kept) = kept {
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Blocks { path, kept }));
    }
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
