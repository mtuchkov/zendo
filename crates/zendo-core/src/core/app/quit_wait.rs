//! The quit waits for the writes (WRITE-7, WRITE-41 to WRITE-45, DOC-36): the root gives the
//! ending the facts of each step and the writes that fail, drops the input of the user while the
//! quit waits but the answers of the window of the quit, judges whether the exit still waits, and
//! sends the failed writes again. The ending keeps the wait, with the fact of the runtime whether a
//! change in order waits (CORE-3). The line and the window are laid in `quit_wait_view.rs`.
use super::{App, Cmd, Commands, FileOp, KeyCode, KeyEvent, MouseButton, MouseEventKind, Msg};
use super::{Overlay, Pointed, Refusal, Target};
use crate::core::app::leaving_group::{self, Again, Answer, Window};
use crate::core::app::{cli, cmd, conflict, leaving};
use crate::keys::QuestionAct;
use std::path::PathBuf;

#[path = "quit_wait_view.rs"]
mod view;
pub(in crate::core) use view::line;

/// The end of each step: the wait of the quit follows the files that it waits for, at the time of
/// the step; with no quit and no wait there is nothing to follow.
pub(in crate::core) fn follow(app: &mut App, cmds: &mut Commands) {
    if !app.quit && !app.leaving.waits() {
        return;
    }
    let files = app.docs.writes_waited();
    let msg = leaving_group::Msg::follow(app.quit, files, app.now.instant);
    leaving::leaving_msg(app, cmds, msg);
}

/// The window of the quit at the time of the step, while the quit waits: the rows of the ending,
/// and a row for each text of a document whose write failed, until a write saves it (WRITE-42,
/// WRITE-43).
pub(in crate::core) fn window(app: &App) -> Option<Window> {
    if !exit_waits(app) || app.leaving.forced() {
        return None;
    }
    let mut window = app.leaving.window(app.now.instant).unwrap_or(Window {
        rows: Vec::new(),
        failed: 0,
        stops: false,
    });
    for path in app.docs.writes_failed() {
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        if !window.rows.iter().any(|(row, _)| *row == name) {
            window.stops = false;
            window
                .rows
                .insert(window.failed, (name, "not saved".to_string()));
            window.failed += 1;
        }
    }
    (!window.rows.is_empty()).then_some(window)
}

/// While a quit is asked, a paste is dropped, not kept for later; a key or a click goes on only to
/// a question on top of the one stack of the overlays: the window of the quit, the question of a
/// backup, or a question that opens with no input, such as the limit of the watches. The rest is
/// dropped (WRITE-7, OVERLAY-2, OVERLAY-5). True when the message is dropped.
pub(in crate::core) fn drops(app: &App, msg: &Msg) -> bool {
    let question = app.overlays.top().is_some_and(|top| {
        matches!(
            top,
            Overlay::QuitWindow
                | Overlay::Conflict
                | Overlay::WatchLimit
                | Overlay::CodexTrust
                | Overlay::RecipeQuestion
                | Overlay::SyntaxQuestion
                | Overlay::MusicQuestion
        )
    });
    match msg {
        Msg::Paste(_) => app.quit,
        Msg::Key(_) | Msg::Pointer(_) => app.quit && !question,
        _ => false,
    }
}

/// A key of the window of the quit, the top overlay: its answer (WRITE-44, WRITE-45, WRITE-49).
pub(in crate::core) fn key(app: &mut App, cmds: &mut Commands, key: &KeyEvent) {
    if let Some(answer) = answer_of(app, key) {
        choose(app, cmds, answer);
    }
}

/// A click on the window of the quit, the top overlay: the answer of its button.
pub(in crate::core) fn click(app: &mut App, cmds: &mut Commands, p: &Pointed) {
    if let Some(answer) = clicked(p) {
        choose(app, cmds, answer);
    }
}

/// The answer of the window goes to the ending, which takes it while the window offers it.
fn choose(app: &mut App, cmds: &mut Commands, answer: Answer) {
    let chosen = leaving_group::Msg::chosen(answer, app.now.instant);
    leaving::leaving_msg(app, cmds, chosen);
}

/// The answer of a key of the window: `esc` goes back (WRITE-49); try again and force the close are actions
/// of the keymap (KEYMAP-5).
fn answer_of(app: &App, key: &KeyEvent) -> Option<Answer> {
    if key.code == KeyCode::Esc {
        return Some(Answer::Back);
    }
    match app.keys.get::<QuestionAct>(key)? {
        QuestionAct::Retry => Some(Answer::Again),
        QuestionAct::Force => Some(Answer::Force),
        _ => None,
    }
}

/// The answer of a click on a button of the window.
fn clicked(p: &Pointed) -> Option<Answer> {
    if p.kind != MouseEventKind::Down(MouseButton::Left) {
        return None;
    }
    p.find(|target| {
        if let Target::QuitAnswer(answer) = target {
            Some(*answer)
        } else {
            None
        }
    })
}

/// The quit waits: for a write of user data, a failed write in the window, a text of a document
/// whose write failed, or a change that the runtime does in order, as it told; not once the user
/// forced the close (WRITE-7, WRITE-43, WRITE-44).
pub(in crate::core) fn exit_waits(app: &App) -> bool {
    let failed_text = !app.leaving.forced() && !app.docs.writes_failed().is_empty();
    app.quit && (app.leaving.holds(cli::writes_done(app)) || failed_text)
}

/// Try again: each failed write goes again as `again` says; the texts and the large documents go
/// through the saves of the quit, once (WRITE-45).
pub(in crate::core) fn again(app: &mut App, cmds: &mut Commands, again: Vec<Again>) {
    let mut texts = false;
    for one in again {
        match one {
            Again::Text => texts = true,
            Again::State => cmd::save_state(app, cmds),
            Again::Op(op) => cmds.push(Cmd::File(op)),
            Again::Cannot => {}
        }
    }
    if texts {
        conflict::quit(app, cmds);
    }
}

/// The write of `file` failed with `error` while the quit waits: the window shows it, and zendo
/// stays open (WRITE-43); `again` says how it goes again.
pub(in crate::core) fn failed(
    app: &mut App,
    cmds: &mut Commands,
    file: PathBuf,
    error: impl FnOnce() -> String,
    again: Again,
) {
    if app.quit {
        let msg = leaving_group::Msg::failed(file, error(), again);
        leaving::leaving_msg(app, cmds, msg);
    }
}

/// A file operation that failed while the quit waits: the window shows it; not a move, whose
/// refusal the docs name (B4B-90), and not a backup that waits for the choice of the user.
pub(in crate::core) fn op_failed<T>(
    app: &mut App,
    cmds: &mut Commands,
    op: &FileOp,
    result: &Result<T, Refusal>,
) {
    let Err(refusal) = result else {
        return;
    };
    let path = match op {
        FileOp::Delete { path } | FileOp::Make { path, .. } | FileOp::MakeFolder { path } => path,
        FileOp::Move { .. } => return,
    };
    let error = match refusal {
        Refusal::Exists => "a file with that name is there".to_string(),
        Refusal::Failed(error) => error.clone(),
        Refusal::Waits { .. } => return,
    };
    failed(app, cmds, path.clone(), || error, Again::Op(op.clone()));
}

#[cfg(test)]
#[path = "quit_wait_tests.rs"]
mod tests;
