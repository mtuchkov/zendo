//! The ask for the diff of the delta pane (ASYNC-4, VIEW-4, VIEW-7): before each frame after
//! messages, while the pane shows and its input changed, the core asks the runtime for the diff,
//! one ask at a time; an input that changes meanwhile is asked for after the answer. The key of the
//! input is made of versions and identities, not of the texts (BUDGET-1).
use super::*;
use crate::core::editor::Pass;

/// The key of the input of the diff of the delta pane at `width` columns: the document, the base
/// and its identity, the version of the text, and the width.
fn key(app: &App, pass: Pass, width: usize) -> u64 {
    let (label, _, base) = crate::core::work::delta_base_of(app);
    let path = app.docs.files().current();
    let seen = app.docs.writer().seen(pass);
    // The text of write mode has a version; the text of a note a hash made once for each text.
    let written = seen.mode() == Mode::Write && seen.path() == path;
    let text = if written { seen.editor().version() } else { crate::core::app::info::note(app).map_or(0, |n| crate::core::ui::stamp(n.text_hash())) };
    crate::core::ui::stamp((crate::core::app::info::identity(app), path, label, base, written, text, width))
}

/// The ask for the diff of the delta pane, when it shows, no ask runs, and the cache has no diff
/// for its input.
pub(crate) fn ask(app: &mut App, cmds: &mut Commands) {
    let pass = Pass::Screen;
    let Some(area) = crate::core::ui::layout(app, pass).pane(Focus::Delta) else { return };
    let width = usize::from(crate::core::ui::delta_plan(app, area).inner.width);
    let key = key(app, pass, width);
    let path = app.docs.files().current().cloned().unwrap_or_default();
    let work = app.docs.work();
    if work.diff_waits(key) || work.diffed(&path).is_some_and(|d| d.key == key) {
        return;
    }
    let (label, old) = crate::core::work::delta_base(app, pass);
    let new = crate::core::work::note_text(app, pass).unwrap_or_default();
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Work(WorkMsg::AskedDiff(key)));
    cmds.push(Cmd::Diff(Box::new(crate::text::decor::DiffAsk { key, path, label, old, new, width })));
}
