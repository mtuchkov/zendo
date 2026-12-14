//! Note to spec (docs/zendo/note-to-spec.md): `[ → spec ]` or `s` gives an agent session the task to
//! turn a note into specifications; the agent chooses to update them or to write new ones. The task
//! goes to the free agent session with the lowest id, else into the chat input of the active one
//! with `/new` (SPEC-1, SPEC-9, SPEC-10). In the float, the button closes the float first (SPEC-6).
use super::*;

pub const SPEC_PROMPT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/resources/note-to-spec.md"
));

/// The label of the button in the head of a note (SPEC-1).
pub const SPEC_BUTTON: &str = "[ → spec ]";

/// The task for the agent: the note, and how to turn it into specifications (SPEC-2, SPEC-4).
pub fn spec_task(rel: &str) -> String {
    SPEC_PROMPT.replace("{{FILE}}", rel)
}

/// The question in the chat for the note `rel`.
pub fn spec_question(rel: &str) -> String {
    format!("Turn {rel} into specifications: update the ones that cover it, or write new ones.")
}

/// The label of the chip that carries the instructions of the task in the chat input (SPEC-10).
const SPEC_CHIP: &str = "note to spec";

/// The file is a note of the notes folder: only a note turns into a spec (SPEC-3).
pub fn is_note(app: &App, path: &Path) -> bool {
    path.starts_with(app.docs.library_view().notes_dir)
        && path.extension().is_some_and(|e| e == "md")
}

/// `s` or a click on `[ → spec ]`: the open note, or the note of the float, goes to spec.
pub(crate) fn note_to_spec(app: &mut App, cmds: &mut Commands) {
    if app.docs.writer().float().is_some() {
        return float_to_spec(app, cmds);
    }
    let Some(path) = app.docs.library_view().current.cloned() else {
        return crate::core::app::info::flash(app, "open a note first");
    };
    send_to_spec(app, cmds, &path);
}

/// The task for the note `path`: to the free agent session with the lowest id, which the chat
/// shows; the task waits there while the chat answers (SPEC-1, SPEC-5, SPEC-9). With no free
/// session, into the chat input of the active one (SPEC-10).
fn send_to_spec(app: &mut App, cmds: &mut Commands, path: &Path) {
    if !is_note(app, path) {
        return crate::core::app::info::flash(
            app,
            format!(
                "only a note of {} turns into a spec",
                crate::core::app::info::rel(app, &app.cfg.notes_dir)
            ),
        );
    }
    let rel = crate::core::app::info::rel(app, path);
    // The chat with the task shows, not a terminal in its place (TERM-37).
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Terms(crate::core::terms_io::choice::Msg::Pane(None)),
    );
    let Some(n) = free_session(app) else {
        return spec_into_input(app, cmds, path, &rel);
    };
    if n == app.state.session {
        crate::core::app::chat::open_panel(app, cmds);
    } else {
        crate::core::app::chat::switch_session(app, cmds, n);
    }
    // The note pane shows the note where the user wrote it, also in a session with a checkout
    // of its own, and the task names that file (SPEC-11).
    if crate::core::app::version::session_path(app, path) != path {
        crate::core::app::files_apply::docs_msg(
            app,
            cmds,
            crate::core::docs::Msg::Files(crate::core::app::FilesMsg::KeepAsIs(path.to_path_buf())),
        );
    }
    if app.docs.library_view().current.map(PathBuf::as_path) != Some(path) {
        crate::core::app::files::open_file(app, cmds, path.to_path_buf());
    }
    if !app.agent.view().shown() || app.cfg.offline {
        return;
    }
    // The task names this file: a title that comes later does not rename it (SPEC-7).
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Titles(crate::core::titles::Msg::KeepName(path.to_path_buf())),
    );
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Input {
            session: crate::core::app::side_info::input_slot(app),
            msg: crate::core::app::ComposerMsg::Context(spec_task(&rel)),
        },
    );
    let scope = crate::core::app::info::scope(app, Pass::Front);
    crate::core::app::chat::ask_about(app, cmds, spec_question(&rel), scope, path.to_path_buf());
    // A task that did not go leaves no context for the next question.
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Input {
            session: crate::core::app::side_info::input_slot(app),
            msg: crate::core::app::ComposerMsg::DropContext,
        },
    );
}

/// The agent session with the lowest id that never got a question, has no session ID, no
/// Claude Code session, and an empty chat input (SPEC-9).
fn free_session(app: &App) -> Option<usize> {
    let asked = |n: usize| {
        app.agent
            .threads()
            .get(&session_key(n))
            .is_some_and(|t| t.busy.is_some() || t.items.last_user().is_some())
    };
    let kept = |n: usize| {
        app.state
            .session(&app.cfg.threads_key(), &session_key(n))
            .is_some()
    };
    (0..SESSIONS).find(|&n| {
        !kept(n)
            && !asked(n)
            && !app.agent.cli().running(n)
            && app.agent.chat().composer(n).is_blank()
    })
}

/// No free session: `/new` and the task at the start of the chat input of the active session,
/// the draft under them; nothing goes. The instructions are a chip of the task, so they go only
/// with it. The chat input of a session in Claude Code goes to Claude Code: no task goes into
/// it (SPEC-10, SPEC-12, SESSIONS-4).
fn spec_into_input(app: &mut App, cmds: &mut Commands, path: &Path, rel: &str) {
    crate::core::app::chat::open_panel(app, cmds);
    if !app.agent.view().shown() || crate::core::app::cli::cli_blocks(app, cmds) {
        return;
    }
    // The task in the input names this file: a title does not rename it (SPEC-7).
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Titles(crate::core::titles::Msg::KeepName(path.to_path_buf())),
    );
    let (question, c) = (spec_question(rel), crate::core::app::info::composer(app));
    let text = c.input().text();
    // The task is in the input already, with `/new` or without it, and with its instructions.
    let rules = c
        .chips()
        .iter()
        .any(|chip| chip.label.contains(SPEC_CHIP) && text.contains(chip.label.as_str()));
    if rules && text.contains(&question) {
        return crate::core::app::info::flash(app, "the task is in the chat input");
    }
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Input {
            session: crate::core::app::side_info::input_slot(app),
            msg: crate::core::app::ComposerMsg::PutFirst {
                text: format!("/new {question}"),
                label: SPEC_CHIP.to_string(),
                context: spec_task(rel),
            },
        },
    );
    let starts = app.keys.key(crate::keys::Pane::Chat, "send").map_or(
        "the task waits in the chat input, for a new thread".to_string(),
        |key| format!("{key} starts a new thread with the task"),
    );
    crate::core::app::info::flash(
        app,
        format!("no free agent session: {starts}; delete /new to ask in this one"),
    );
}

/// `[ → spec ]` in the float: save the note, close the float, open the note in the note pane,
/// and send the task at once, with the name that the file has. A title that comes later goes
/// into the note and does not rename the file (SPEC-6, SPEC-7, SPEC-8).
fn float_to_spec(app: &mut App, cmds: &mut Commands) {
    crate::core::app::files::save(app, cmds);
    let Some(path) = app.docs.writer().path().cloned() else {
        return crate::core::app::info::flash(app, "the note has no text yet");
    };
    crate::core::app::float::close_float(app, cmds);
    // A float over a session on the full screen: the note and the chat show (FLOAT-14).
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Terms(crate::core::terms_io::choice::Msg::View(None)),
    );
    crate::core::app::files::open_file(app, cmds, path.clone());
    send_to_spec(app, cmds, &path);
}

#[cfg(test)]
#[path = "spec_tests.rs"]
mod tests;
