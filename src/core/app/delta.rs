//! The root side of the delta pane of the work (`core::work`): its keys and its wheel, its fit to
//! the screen, and the ask for its diff (ASYNC-4, VIEW-4, VIEW-7). Before each frame after
//! messages, while the pane shows and its input changed, the core asks the runtime for the diff,
//! one ask at a time; an input that changes meanwhile is asked for after the answer. The key of
//! the input is made of versions and identities, not of the texts (BUDGET-1).
use crate::core::app::{App, Commands, Focus, Mode};
use crate::keys::DeltaAct;

/// The next base of the delta (WORK-6).
pub fn switch_base(app: &mut App, cmds: &mut Commands) {
    crate::core::app::work::work_msg(app, cmds, crate::core::work::Msg::SwitchBase);
}

/// A key of the delta pane (WORK-6, WORK-8, WORK-9).
pub(crate) fn key(app: &mut App, cmds: &mut Commands, act: Option<DeltaAct>) {
    let page = crate::core::app::fit::view_height(app)
        .saturating_sub(3)
        .max(1);
    match act {
        Some(DeltaAct::Close) => {
            close(app, cmds);
            app.focus = Focus::Note;
        }
        Some(DeltaAct::Base) => switch_base(app, cmds),
        Some(DeltaAct::Ask) => crate::core::app::work::ask_about_delta(app, cmds),
        Some(DeltaAct::Recap) => crate::core::app::work::recap::recap_now(app, cmds),
        Some(DeltaAct::Write) if app.docs.writer().mode() == Mode::Read => {
            crate::core::app::files::start_write(app, cmds, false)
        }
        Some(DeltaAct::Down) => scroll(app, cmds, false, 1),
        Some(DeltaAct::Up) => scroll(app, cmds, true, 1),
        Some(DeltaAct::PageDown) => scroll(app, cmds, false, page),
        Some(DeltaAct::PageUp) => scroll(app, cmds, true, page),
        Some(DeltaAct::Top) => top(app, cmds),
        Some(DeltaAct::Bottom) => {
            crate::core::app::work::work_msg(app, cmds, crate::core::work::Msg::Bottom)
        }
        _ => {}
    }
}

/// Scroll the delta by `n` rows: a scroll counts as work on the note (WORK-1).
pub(crate) fn scroll(app: &mut App, cmds: &mut Commands, up: bool, n: usize) {
    crate::core::app::work::work_msg(app, cmds, crate::core::work::Msg::Scroll { up, n });
    crate::core::app::work::interact(app, cmds, 1);
}

/// The delta pane closes.
pub(crate) fn close(app: &mut App, cmds: &mut Commands) {
    crate::core::app::work::work_msg(app, cmds, crate::core::work::Msg::Close);
}

/// The delta goes to its top, as for a document that opens.
pub(crate) fn top(app: &mut App, cmds: &mut Commands) {
    crate::core::app::work::work_msg(app, cmds, crate::core::work::Msg::Top);
}

/// The screen shows the delta pane with `max` as the last first row of its text: the scroll stays
/// in the text (LAYOUT-3).
pub(crate) fn fit(app: &mut App, max: usize) {
    let said = app.docs.update(
        crate::core::docs::Msg::Work(crate::core::work::Msg::Fit(max)),
        app.now,
    );
    debug_assert!(said.is_empty(), "a fit tells nothing: {said:?}");
}

/// The key of the input of the diff of the delta pane at `width` columns: the document, the base
/// and its identity, the version of the text, and the width.
fn diff_key(app: &App, pass: crate::core::app::Pass, width: usize) -> u64 {
    let (label, _, base) = crate::core::app::work::delta_base_of(app);
    let path = app.docs.library_view().current;
    let seen = app.docs.writer().seen(pass);
    // The text of write mode has a version; the text of a note a hash made once for each text.
    let written = seen.mode() == Mode::Write && seen.path() == path;
    let text = if written {
        seen.editor().version()
    } else {
        crate::core::app::info::note(app).map_or(0, crate::core::ui::text_stamp)
    };
    crate::core::ui::stamp((
        crate::core::app::info::identity(app),
        path,
        label,
        base,
        written,
        text,
        width,
    ))
}

/// The ask for the diff of the delta pane, when it shows, no ask runs, and the cache has no diff
/// for its input.
pub(crate) fn ask_diff(app: &mut App, cmds: &mut Commands) {
    let pass = crate::core::app::Pass::Screen;
    let Some(area) = crate::core::ui::layout(app, pass).pane(Focus::Delta) else {
        return;
    };
    let width = usize::from(crate::core::ui::delta_plan(app, area).inner.width);
    let key = diff_key(app, pass, width);
    let path = app.docs.library_view().current.cloned().unwrap_or_default();
    let work = app.docs.work();
    if work.diff_waits(key) || work.diffed(&path).is_some_and(|d| d.key == key) {
        return;
    }
    let (label, old) = crate::core::app::work::delta_base(app, pass);
    let new = crate::core::app::work::note_text(app, pass).unwrap_or_default();
    let ask = Box::new(crate::text::decor::DiffAsk {
        key,
        path,
        label,
        old,
        new,
        width,
    });
    crate::core::app::work::work_msg(app, cmds, crate::core::work::Msg::AskDiff(ask));
}
