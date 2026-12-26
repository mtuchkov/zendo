//! The steps of a turn in the transcript: open a step, open its file, add its result to the
//! question (docs/zendo/interactivity.md: INTER-2, INTER-9, INTER-10, INTER-15).
use super::{App, Cmd, Commands, Focus, Place, StepOutput, Ticket, Why, chips};
use crate::core::app::{Task, events, files, info, overlays, side_info};
use crate::core::screen::side;
use crate::core::shared::disk::Source;
use crate::core::{agent, app};
use std::path::PathBuf;

#[path = "steps_model.rs"]
mod model;
pub use model::StepWait;
use model::{StepMsg, StepOut};

/// `o` or a click on a step: open or close it; on the line of a run, all of its steps (INTER-2).
/// The group finds the step under the cursor of the transcript.
pub(in crate::core) fn toggle_step(app: &mut App, cmds: &mut Commands) {
    let key = info::key(app);
    events::agent_msg(app, cmds, agent::Msg::toggle_step(key));
}

/// A click in the transcript: on the file of a step, the file opens at its line (INTER-9); on
/// another part of a step, the step opens or closes (INTER-2).
pub(in crate::core) fn click_step(app: &mut App, cmds: &mut Commands) {
    let key = info::key(app);
    events::agent_msg(app, cmds, agent::Msg::click_step(key));
}

/// The group gives the file of a step to open, at its line, with the output that the step kept
/// (INTER-9, INTER-15).
pub(in crate::core) fn step_file_said(app: &mut App, cmds: &mut Commands, out: agent::Out) {
    if let agent::Out::OpenStepFile {
        place,
        line,
        output,
    } = out
    {
        open_step_file(app, cmds, place, line, output);
    }
}

/// Opens the file `place` of a step at its `line`, as a click on it does (INTER-9). The runtime
/// tells whether the place is a file here; the file opens with its answer, and the output of the
/// step goes with it for a line past the end of the file (INTER-15). A new click replaces the read
/// of the one before, which is cancelled: only the latest click opens its file (TICKET-1,
/// TICKET-6, S81-74).
pub(in crate::core) fn open_step_file(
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
    Cmd::cancel(Task::Step, replaced)
        .into_iter()
        .for_each(|cancel| cmds.push(cancel));
    let source = Source::File(app.cfg.root.join(&place));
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
pub(in crate::core) fn drop_step_read(app: &mut App, cmds: &mut Commands) {
    let StepOut::Cancelled(waited) = app.step_read.update(StepMsg::Cancel) else {
        return;
    };
    Cmd::cancel(Task::Step, waited)
        .into_iter()
        .for_each(|cancel| cmds.push(cancel));
}

/// The file of a step was read: it opens at its line, or the place is no file here. The answer of
/// a click that a later click replaced, or that comes when the view of the click changed, changes
/// nothing (TICKET-1, S81-74, A5R-40).
pub(in crate::core) fn step_read(
    app: &mut App,
    cmds: &mut Commands,
    (place, line, output, ticket): (String, Option<u32>, Option<StepOutput>, Ticket),
    there: bool,
) {
    if app.step_read.update(StepMsg::Answer(ticket, view_of(app))) != StepOut::Counts(true) {
        return;
    }
    if !there {
        return info::flash(app, format!("{place} is not a file here"));
    }
    files::open_file(app, cmds, app.cfg.root.join(&place));
    if let Some(l) = line {
        files::when_open(
            app,
            cmds,
            Place::Step {
                line: l.saturating_sub(1) as usize,
                output,
            },
        );
    }
}

/// `a` on a step without a selection: its title, its input and the end of its output go to the
/// question as a chip (INTER-10). True when the cursor is on a step.
pub(in crate::core) fn step_to_chat(app: &mut App, cmds: &mut Commands) -> bool {
    // The agent group finds the step under the cursor and adds its chip (INTER-10).
    let step = agent::Wish::StepToChat {
        key: info::key(app),
        slot: side_info::input_slot(app),
    };
    let outs = super::chat::input_of(app, cmds, agent::Msg::Wish(step));
    let added = |o: &agent::Out| matches!(o, agent::Out::Told(agent::Told::StepAdded));
    if !outs.iter().any(added) {
        return false;
    }
    let label = super::chat::label_of(outs);
    info::flash(
        app,
        format!(
            "{} is in the chat",
            label.trim_matches([chips::OPEN, chips::CLOSE])
        ),
    );
    true
}

/// The view that the user sees: the agent session, the document, the mode, the pane in focus, the
/// overlays in their order, the side panels, the view of the tree and the session view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::core) struct View {
    session: usize,
    doc: Option<PathBuf>,
    /// Write mode is on in the editor in front.
    writes: bool,
    focus: Focus,
    /// The stack of the overlays: it follows the open flags of their parts before each message
    /// and after it (`step::step`), so it holds them at the click and at the answer (A5R-61).
    overlays: Vec<app::Overlay>,
    sides: [(side::Side, bool); 4],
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
        writes: app.docs.writing(),
        focus: app.focus,
        overlays: app.overlays.bottom_up().collect(),
        sides: overlays::sides_now(app),
        tree: app.state.tree_view.clone(),
        cli: app.agent.full_screen(),
    }
}

#[cfg(test)]
#[path = "steps_tests.rs"]
mod tests;
