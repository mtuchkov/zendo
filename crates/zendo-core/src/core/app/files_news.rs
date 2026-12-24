//! The news of the disk and of the writes: files that changed, writes that ended or failed.
use super::{before_look, look_now};
use crate::core::agent::{hold, jobs, recaps};
use crate::core::app::chip_keys::tools;
use crate::core::app::read::large;
use crate::core::app::{
    App, Commands, Overlay, PathBuf, attention, branch, events, files_apply, find, info,
    library as app_library, new, tips as app_tips, tree, undo, version, wake, work, worktree,
};
use crate::core::docs::{library as core_library, writes};
use crate::core::screen::tips as core_tips;
use crate::core::shared::AfterWrite;
use crate::core::{agent, docs, shared};
use std::mem;

/// What the runtime tells the writes goes to the docs group (COMP-6). A write that the runtime
/// did lets the steps that waited for it go on; a failed one is told once, and keeps its text in
/// the editor, marked as not saved (WRITE-3, FAIL-1).
pub(in crate::core) fn writes_news(app: &mut App, cmds: &mut Commands, news: docs::News) {
    for out in app.docs.update(docs::Msg::News(news), app.now) {
        match out {
            docs::Out::Writes(writes::Out::Go(steps)) => written(app, cmds, steps),
            docs::Out::Writes(writes::Out::Failed {
                path,
                error,
                stopped,
            }) => not_written(app, cmds, path, error, stopped),
            docs::Out::Writes(writes::Out::Placed { asked, at }) => {
                files_apply::note_placed(app, cmds, &asked, &at)
            }
            out => files_apply::docs_said(app, cmds, out),
        }
    }
}

/// The runtime wrote a document: the steps that waited for its writes go on.
fn written(app: &mut App, cmds: &mut Commands, steps: Vec<AfterWrite>) {
    events::agent_msg(
        app,
        cmds,
        agent::Msg::Jobs(jobs::Msg::Recaps(recaps::Msg::Stir)),
    );
    steps
        .into_iter()
        .for_each(|step| undo::after_write(app, cmds, step));
}

/// The runtime could not write the document `path`: the user sees why once. `stopped`: an exit
/// stopped for its text already.
fn not_written(app: &mut App, cmds: &mut Commands, path: PathBuf, error: String, stopped: bool) {
    // WRITE-7, FAIL-1: a write that fails during the exit keeps zendo open, once for its text
    // (S76-3).
    let stop = app.quit && !stopped;
    if stop {
        files_apply::docs_msg(app, cmds, docs::Msg::Writes(writes::Msg::ExitStopped(path)));
    }
    info::flash(app, format!("not saved: {error}"));
    if stop {
        app.quit = false;
        info::flash(
            app,
            format!(
                "not saved: {error} · zendo stays open: copy the text, or quit again to leave without it"
            ),
        );
    }
}

/// What the runtime tells the library goes to it through the docs group (COMP-6). A look goes with
/// what the root does first: the library gets the active agent session; then the library tells what
/// changed (`seen_changed`), and the docs group gives the backups of a look that the library took to
/// their question (WRITE-23, TICKET-1).
pub(in crate::core) fn library_news(app: &mut App, cmds: &mut Commands, news: core_library::News) {
    if let core_library::News::Seen(_) = &news {
        before_look(app, cmds);
    }
    files_apply::docs_msg(app, cmds, docs::Msg::News(docs::News::Library(news)));
}

/// What follows from what a look changed.
pub(in crate::core) fn seen_changed(
    app: &mut App,
    cmds: &mut Commands,
    mut changed: shared::Changed,
) {
    // The facts of this look can name paths that no look was asked about, such as the last
    // document of the session in a worktree that the model did not know: the screen follows
    // the session at the answer of one more look, which asks about them (FILES-51).
    // The same holds when the worktree of the session came with this look (FILES-38).
    let watched = |app: &mut App, cmds: &mut Commands| {
        let named = branch::named_paths(app);
        app_library::watch(app, cmds, named)
    };
    if (changed.follow || changed.worktree) && watched(app, cmds) {
        changed.follow = false;
        app_library::follow_at_look(app, cmds);
        look_now(app, cmds);
        if mem::take(&mut changed.worktree) && app.state.tree {
            info::scan_tree(app, cmds);
        }
    }
    // The file of the delta pane in git HEAD can be different now.
    if changed.git || changed.notes {
        work::head_again(app, cmds);
        events::agent_msg(
            app,
            cmds,
            agent::Msg::Jobs(jobs::Msg::Recaps(recaps::Msg::Stir)),
        );
    }
    if changed.worktree || changed.follow {
        // The checkout of the active agent session came or went, or the session is a
        // different one: its version of the open document shows, and the tree lists the
        // checkout and shows the open document (FILES-38, FILES-32, FILES-58).
        version::follow_session(app, cmds);
        if changed.worktree && app.state.tree {
            info::scan_tree(app, cmds);
        }
        tree::follow_open_file(app, cmds);
    }
    if changed.follow {
        new::start_has_disk(app, cmds);
    }
    if changed.absent && app.overlays.has(Overlay::Find) {
        // A recent file that is gone does not show (FIND-7).
        find::run_again(app, cmds);
    }
    if changed.structure {
        tree::load_structure(app, cmds);
    }
    if changed.notes {
        large::touched(app, cmds);
        app_library::reload_soon(app, cmds);
        work::mark_tree(app, cmds);
    }
}

/// The steps that follow the state and the time, after a message (`wake::after`).
pub(in crate::core) fn settle(app: &mut App, cmds: &mut Commands) {
    app_tips::tips_msg(
        app,
        cmds,
        core_tips::Msg::MusicWaits(app_tips::music_waits(app)),
    );
    version::peek_tick(app, cmds);
    if tree::tree_stale(app, cmds) {
        info::scan_tree(app, cmds);
        work::mark_tree(app, cmds);
    }
    work::sync_visit(app, cmds);
    find::track_recent(app, cmds);
    worktree::worktree_recap_tick(app, cmds);
    work::agent_settle(app, cmds);
    events::agent_msg(
        app,
        cmds,
        agent::Msg::Hold(hold::Msg::Tick(app.now.instant)),
    );
    attention::attention_tick(app, cmds);
    tools::doc_msg(app, cmds, false);
    wake::settle_times(app, cmds);
}
