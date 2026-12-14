//! The steps of a turn in the transcript: open a step, open its file, add its result to the
//! question (docs/zendo/interactivity.md: INTER-2, INTER-9, INTER-10, INTER-15).
use super::{
    App, CHAT_MARK, Cmd, Commands, Focus, Item, Mode, Place, Refreeze, StepOutput, Ticket, ToolUse,
    Why, chips,
};

#[path = "steps_model.rs"]
mod model;
pub use model::StepWait;
use model::{StepMsg, StepOut};

/// `o` or a click on a step: open or close it; on the line of a run, all of its steps (INTER-2).
/// True when the cursor is on a step.
pub(crate) fn toggle_step(app: &mut App, cmds: &mut Commands) -> bool {
    let Some((item, step)) = step_at_cursor(app) else {
        return false;
    };
    let key = crate::core::app::info::key(app);
    if !matches!(
        app.agent
            .threads()
            .get(&key)
            .and_then(|t| t.items.get(item)),
        Some(Item::Tools { .. })
    ) {
        return false;
    }
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Transcript(crate::core::transcript::Msg::Step { key, item, step }),
    );
    // The rows below the step move: the transcript freezes the new ones (PANES-56).
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::View(crate::core::app::ViewMsg::Refreeze(Refreeze::Step)),
    );
    true
}

/// A click in the transcript: on the file of a step, the file opens at its line (INTER-9); on
/// another part of a step, the step opens or closes (INTER-2).
pub(crate) fn click_step(app: &mut App, cmds: &mut Commands) {
    let (row, col) = app.agent.view().transcript().cursor();
    let Some((place, line, output)) = step_file_at(app, row, col) else {
        toggle_step(app, cmds);
        return;
    };
    open_step_file(app, cmds, place, line, output);
}

/// Opens the file `place` of a step at its `line`, as a click on it does (INTER-9). The runtime
/// tells whether the place is a file here; the file opens with its answer, and the output of the
/// step goes with it for a line past the end of the file (INTER-15). A new click replaces the read
/// of the one before, which is cancelled: only the latest click opens its file (TICKET-1,
/// TICKET-6, S81-74).
pub fn open_step_file(
    app: &mut App,
    cmds: &mut Commands,
    place: String,
    line: Option<u32>,
    output: Option<StepOutput>,
) {
    let StepOut::Ticket(ticket, replaced) = app.step_read.update(StepMsg::Click(view_of(app)))
    else {
        return;
    };
    Cmd::cancel(crate::core::app::Task::Step, replaced)
        .into_iter()
        .for_each(|cancel| cmds.push(cancel));
    let source = crate::docs::disk::Source::File(app.cfg.root.join(&place));
    cmds.push(Cmd::Read {
        why: Why::Step {
            place,
            line,
            output,
            ticket,
        },
        source,
    });
}

/// The user went elsewhere before the file of a step click was read: another file opens, a link
/// is asked, write mode starts, the agent session changes or the chat closes. The read ends with
/// no answer: it is cancelled, and a late answer opens nothing (TICKET-1, TICKET-7, A5R-3,
/// A5R-10, A5R-11, A5R-20).
pub(crate) fn drop_step_read(app: &mut App, cmds: &mut Commands) {
    let StepOut::Cancelled(waited) = app.step_read.update(StepMsg::Cancel) else {
        return;
    };
    Cmd::cancel(crate::core::app::Task::Step, waited)
        .into_iter()
        .for_each(|cancel| cmds.push(cancel));
}

/// The file of a step was read: it opens at its line, or the place is no file here. The answer of
/// a click that a later click replaced, or that comes when the view of the click changed, changes
/// nothing (TICKET-1, S81-74, A5R-40).
pub(crate) fn step_read(
    app: &mut App,
    cmds: &mut Commands,
    (place, line, output, ticket): (String, Option<u32>, Option<StepOutput>, Ticket),
    there: bool,
) {
    if app.step_read.update(StepMsg::Answer(ticket, view_of(app))) != StepOut::Counts(true) {
        return;
    }
    if !there {
        return crate::core::app::info::flash(app, format!("{place} is not a file here"));
    }
    crate::core::app::files::open_file(app, cmds, app.cfg.root.join(&place));
    if let Some(l) = line {
        crate::core::app::files::when_open(
            app,
            cmds,
            Place::Step {
                line: l.saturating_sub(1) as usize,
                output,
            },
        );
    }
}

/// The lines at the end of the output of a step that `a` puts into the question: a step keeps up
/// to 1 MB (ACT-16), more than a question takes (INTER-10, W2R-4).
const CHIP_LINES: usize = 200;

/// `a` on a step without a selection: its title, its input and the end of its output go to the
/// question as a chip (INTER-10). True when the cursor is on a step.
pub(crate) fn step_to_chat(app: &mut App, cmds: &mut Commands) -> bool {
    if app.agent.view().transcript().selecting() {
        return false;
    }
    let Some((item, Some(j))) = step_at_cursor(app) else {
        return false;
    };
    let Some(u) = step(app, item, j) else {
        return false;
    };
    let mut ctx = format!("A step of the agent in this chat: {}\n", u.title);
    ctx.extend(u.info.input.iter().map(|i| format!("Input: {i}\n")));
    ctx.extend(u.info.exit.iter().map(|c| format!("Exit code: {c}\n")));
    let skip = u.info.output.len().saturating_sub(CHIP_LINES);
    ctx.extend(u.info.output[skip..].iter().map(|l| format!("> {l}\n")));
    let base = format!("{CHAT_MARK} {}", chips::text_label(&u.title));
    let label = super::chat::label_of(super::chat::input(
        app,
        cmds,
        crate::core::app::ComposerMsg::AddChip {
            base,
            context: Some(ctx),
            attach: None,
            at_end: true,
        },
    ));
    crate::core::app::info::flash(
        app,
        format!(
            "{} is in the chat",
            label.trim_matches([chips::OPEN, chips::CLOSE])
        ),
    );
    true
}

/// The item and the step at the row of the transcript cursor; no step for the line of a run.
fn step_at_cursor(app: &App) -> Option<(usize, Option<usize>)> {
    let tr = app.agent.view().transcript();
    tr.step_at(tr.cursor().0, &app.agent.view().rows(app.agent.threads()))
}

/// The step `j` of the item `item` of the thread on screen.
fn step(app: &App, item: usize, j: usize) -> Option<&ToolUse> {
    match app
        .agent
        .threads()
        .get(&crate::core::app::info::key(app))?
        .items
        .get(item)?
    {
        Item::Tools { uses, .. } => uses.get(j),
        _ => None,
    }
}

/// The file of the step at `row`, its line and the output that it kept, when `col` is on the file
/// in that row.
fn step_file_at(
    app: &App,
    row: usize,
    col: usize,
) -> Option<(String, Option<u32>, Option<StepOutput>)> {
    let rows = app.agent.view().rows(app.agent.threads());
    let (item, Some(j)) = app.agent.view().transcript().step_at(row, &rows)? else {
        return None;
    };
    let u = step(app, item, j)?;
    let place = u.info.place.clone().filter(|p| !p.is_empty())?;
    let text = rows.text(row)?;
    let start = text[..text.find(&place)?].chars().count();
    let title = if u.title.is_empty() {
        place.clone()
    } else {
        u.title.clone()
    };
    let output = || {
        (!u.info.output.is_empty()).then(|| StepOutput {
            title,
            lines: u.info.output.clone(),
        })
    };
    (start..start + place.chars().count())
        .contains(&col)
        .then(|| (place, u.info.line, output()))
}

/// The view that the user sees: the agent session, the document, the mode, the pane in focus, the
/// overlays in their order, the side panels, the view of the tree and the session view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct View {
    session: usize,
    doc: Option<std::path::PathBuf>,
    mode: Mode,
    focus: Focus,
    /// The stack of the overlays: it follows the open flags of their parts before each message
    /// and after it (`step::step`), so it holds them at the click and at the answer (A5R-61).
    overlays: Vec<crate::core::app::Overlay>,
    sides: [(crate::core::side::Side, bool); 4],
    tree: String,
    cli: Option<usize>,
}

/// The view of `app` now.
fn view_of(app: &App) -> View {
    View {
        session: app.state.session,
        doc: app
            .docs
            .library_view()
            .opening
            .or(app.docs.library_view().current)
            .cloned(),
        mode: app.docs.writer().mode(),
        focus: app.focus,
        overlays: app.overlays.bottom_up().collect(),
        sides: crate::core::app::overlays::sides_now(app),
        tree: app.state.tree_view.clone(),
        cli: app.agent.cli().view(),
    }
}

#[cfg(test)]
#[path = "steps_tests.rs"]
mod tests;
