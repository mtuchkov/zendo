//! The root side of the delta pane of the work (`core::docs::work`): its keys and its wheel, its
//! fit to the screen, and the ask for its diff (ASYNC-4, VIEW-4, VIEW-7). Before each frame after
//! messages, while the pane shows and its input changed, the core asks the runtime for the diff,
//! one ask at a time; an input that changes meanwhile is asked for after the answer. The key of the
//! input is made of versions and identities, not of the texts (BUDGET-1).
use crate::core::app::work::recap;
use crate::core::app::{App, Commands, Focus, files, fit as app_fit, info, work as app_work};
use crate::core::docs::work as core_work;
use crate::core::{app, docs, ui};
use crate::keys::DeltaAct;
use crate::text::decor::DiffAsk;
use std::path::PathBuf;

/// The next base of the delta (WORK-6).
pub fn switch_base(app: &mut App, cmds: &mut Commands) {
    app_work::work_msg(app, cmds, core_work::Msg::SwitchBase);
}

/// A key of the delta pane (WORK-6, WORK-8, WORK-9).
pub(in crate::core) fn key(app: &mut App, cmds: &mut Commands, act: Option<DeltaAct>) {
    let page = app_fit::view_height(app).saturating_sub(3).max(1);
    match act {
        Some(DeltaAct::Close) => {
            close(app, cmds);
            app.focus = Focus::Note;
        }
        Some(DeltaAct::Base) => switch_base(app, cmds),
        Some(DeltaAct::Ask) => app_work::ask_about_delta(app, cmds),
        Some(DeltaAct::Recap) => recap::recap_now(app, cmds),
        Some(DeltaAct::Write) if !app.docs.writing() => files::start_write(app, cmds, false),
        Some(DeltaAct::Down) => scroll(app, cmds, false, 1),
        Some(DeltaAct::Up) => scroll(app, cmds, true, 1),
        Some(DeltaAct::PageDown) => scroll(app, cmds, false, page),
        Some(DeltaAct::PageUp) => scroll(app, cmds, true, page),
        Some(DeltaAct::Top) => top(app, cmds),
        Some(DeltaAct::Bottom) => app_work::work_msg(app, cmds, core_work::Msg::Bottom),
        _ => {}
    }
}

/// Scroll the delta by `n` rows: a scroll counts as work on the note (WORK-1).
pub(in crate::core) fn scroll(app: &mut App, cmds: &mut Commands, up: bool, n: usize) {
    app_work::work_msg(app, cmds, core_work::Msg::Scroll { up, n });
    app_work::interact(app, cmds, 1);
}

/// The delta pane closes.
pub(in crate::core) fn close(app: &mut App, cmds: &mut Commands) {
    app_work::work_msg(app, cmds, core_work::Msg::Close);
}

/// The delta goes to its top, as for a document that opens.
pub(in crate::core) fn top(app: &mut App, cmds: &mut Commands) {
    app_work::work_msg(app, cmds, core_work::Msg::Top);
}

/// The screen shows the delta pane with `max` as the last first row of its text: the scroll stays
/// in the text (LAYOUT-3).
pub(in crate::core) fn fit(app: &mut App, max: usize) {
    let said = app
        .docs
        .update(docs::Msg::Work(core_work::Msg::Fit(max)), app.now);
    debug_assert!(said.is_empty(), "a fit tells nothing: {said:?}");
}

/// The key of the input of the diff of the delta pane at `width` columns: the document, the base
/// and its identity, the version of the text, and the width.
fn diff_key(app: &App, pass: app::Pass, width: usize) -> u64 {
    let (label, base) = app_work::delta_label(app);
    let path = app.docs.library_view().current;
    // The text of write mode has a version; the text of a note a hash made once for each text.
    let written = app.docs.writes_in(pass) && app.docs.path_in(pass) == path;
    let text = if written {
        app.docs.version_in(pass)
    } else {
        info::note_facts(app).map_or(0, |n| ui::stamp(&n.key))
    };
    ui::stamp((info::identity(app), path, label, base, written, text, width))
}

/// The ask for the diff of the delta pane, when it shows, no ask runs, and the cache has no diff
/// for its input.
pub(in crate::core) fn ask_diff(app: &mut App, cmds: &mut Commands) {
    let pass = app::Pass::Screen;
    let Some(area) = ui::layout(app, pass).pane(Focus::Delta) else {
        return;
    };
    let width = usize::from(ui::delta_plan(app, area).inner.width);
    let key = diff_key(app, pass, width);
    let path = app.docs.library_view().current.cloned().unwrap_or_default();
    app_work::work_msg(app, cmds, core_work::Msg::WantDiff { path, key, width });
}

/// The work wants the diff of the input `key` of `path` at `width`: the ask takes the base and the
/// text of the note (ASYNC-4, VIEW-4).
pub(in crate::core) fn diff_wanted(
    app: &mut App,
    cmds: &mut Commands,
    path: PathBuf,
    key: u64,
    width: usize,
) {
    let pass = app::Pass::Screen;
    let (label, old) = app_work::delta_base(app, pass);
    let new = app_work::note_text(app, pass).unwrap_or_default();
    let ask = Box::new(DiffAsk {
        key,
        path,
        label,
        old,
        new,
        width,
    });
    app_work::work_msg(app, cmds, core_work::Msg::AskDiff(ask));
}
