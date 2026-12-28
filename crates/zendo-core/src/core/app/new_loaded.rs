//! The start after its first answers: the saved state, the first documents and the first look at
//! the disk.
use super::{DISK, NOTES, Saved};
use crate::core::app::shown;
use crate::core::app::{
    App, Commands, Focus, PathBuf, events, files, find, forks, info, library, modes, note_tabs,
    theme, tree,
};
use crate::core::screen::look;
use crate::core::{agent, docs};

/// The saved state came: the theme, the agent session, the chat inputs as the user left
/// them (CLAUDE-45). The look at the disk that follows opens the last document of the
/// session (FILES-55), and the structure file gives the tree its view.
pub(in crate::core) fn state_loaded(app: &mut App, cmds: &mut Commands, saved: Saved) {
    let Saved { mut state, logs } = saved;
    // Each start shows the structure view, else docs; the view of the last run goes (FILES-66).
    state.tree_view.clear();
    state.tree_all = false;
    modes::look_msg(app, cmds, look::Msg::show(theme::index_of(&state.theme)));
    note_tabs::clean_keys(app, &mut state);
    app.state = *state;
    // The tabs of the state replace the tabs of the model, and their questions (TICKET-7).
    note_tabs::load_tabs(app, cmds);
    // What the store of the history tells of its load goes nowhere; the copy keeps what the
    // group tells of write mode and the float (D-R1-2).
    let logs = docs::Msg::Logs(docs::LogsMsg::Loaded(logs, app.state.session));
    shown::docs(app, logs);
    let drafts = app.state.drafts.clone();
    events::agent_msg(app, cmds, agent::Msg::chat_load(drafts));
    library::follow_at_look(app, cmds);
    let moves = app
        .state
        .moves
        .iter()
        .map(|(old, new)| (PathBuf::from(old), PathBuf::from(new)))
        .collect();
    tree::own_moves(app, cmds, moves);
    files::look_now(app, cmds);
    tree::load_structure(app, cmds);
    forks::restore_forks(app, cmds);
}

/// The first look at the disk with the saved state came: the start knows the agent session and its
/// worktree.
pub(in crate::core) fn knows_session(app: &App) -> bool {
    app.start_waits & DISK == 0
}

/// The first documents came.
pub(in crate::core) fn start_has_notes(app: &mut App, cmds: &mut Commands) {
    start_step(app, cmds, NOTES);
}

/// The first look at the disk with the saved state came.
pub(in crate::core) fn start_has_disk(app: &mut App, cmds: &mut Commands) {
    start_step(app, cmds, DISK);
}

/// One thing of the start came. With the documents and the look: the document on the screen
/// is not a new recent file, and the tree that was open last time fills; with no document,
/// zendo starts in it.
fn start_step(app: &mut App, cmds: &mut Commands, came: u8) {
    if app.start_waits & came == 0 {
        return;
    }
    app.start_waits &= !came;
    if app.start_waits != 0 {
        return;
    }
    let seen = app.docs.library_view().current.cloned();
    find::started(app, cmds, seen);
    if app.state.tree {
        info::scan_tree(app, cmds);
        if app.docs.library_view().current.is_none() {
            app.focus = Focus::Tree;
        }
    }
}
