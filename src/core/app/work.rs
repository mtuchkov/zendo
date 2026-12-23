//! The root side of the work on a document, the component `core::work` under the docs group
//! (COMP-3, COMP-7): the root names the messages of the work here and in `app::delta`, the root
//! side of the delta pane. It gives the work the visits and the recaps of the heads, asks it for
//! the base, and does what the work tells: the focus, the commands, a visit that counted in the
//! state, and the changes of the note in the chat. The jobs of the agent that write recaps,
//! titles, names, metadata and reviews are its submodules.

#[path = "work_image_names.rs"]
mod image_names;
#[path = "work_meta.rs"]
mod meta;
#[path = "work_names.rs"]
pub mod names;
#[path = "work_recap.rs"]
pub mod recap;
#[path = "work_review.rs"]
pub mod review;
#[path = "work_title.rs"]
mod title;

pub(crate) use image_names::name_image;
pub(crate) use meta::ask_for_meta;
pub(crate) use meta::{ask_meta, meta_done, meta_write};
pub(crate) use names::{name_at, named, names_said};
pub(crate) use recap::{
    keep_recap, recap_asked, recap_at, recap_auto, recap_tick, start_recap, title_job_answered,
};
pub use review::{
    REVIEW_CHORD, REVIEW_LINES, Review, Reviews, drop_old_review, parse_review, review_key,
    review_of,
};
pub(crate) use review::{review_hint, review_now, start_review};
pub(crate) use title::{title_answered, title_on_close, titles_said};

use crate::core::app::{
    App, Commands, ComposerMsg, DELTA_QUESTION, Focus, Mode, Task, chat, cmd, events, files_apply,
    fit, info, library, side_info, tree,
};
use crate::core::jobs::RecapJob;
use crate::core::shared::agent::Cmd;
use crate::core::shared::state::{Recap, Snapshot};
use crate::core::shared::{RECAP_PREFIX, RecapInput};
use crate::core::{agent, app, docs, jobs, recaps, ui, work};
use crate::docs::delta;
use crate::text::decor::DeltaText;
use crate::text::fnv;
use crate::text::worktree;
use chrono::Local;
use std::path::{Path, PathBuf};
use std::time::Instant;

/// The text of the note on screen, with unsaved edits.
pub fn note_text(app: &App, pass: app::Pass) -> Option<String> {
    if app.docs.writer().seen(pass).mode() == Mode::Write
        && app.docs.writer().seen(pass).path() == app.docs.library_view().current
    {
        return Some(format!(
            "{}\n",
            app.docs.writer().seen(pass).editor().text().trim_end()
        ));
    }
    info::note_facts(app).map(|n| n.body.to_string())
}

// ----- visits ------------------------------------------------------------

/// Count scrolls and clicks on the note on screen.
pub fn interact(app: &mut App, cmds: &mut Commands, n: u32) {
    sync_visit(app, cmds);
    work_msg(app, cmds, work::Msg::Interact(n));
}

pub fn mark_edited(app: &mut App, cmds: &mut Commands) {
    sync_visit(app, cmds);
    work_msg(app, cmds, work::Msg::Edited);
}

/// Ask the work which document its visit that counts is of: it answers with `Out::CountedVisit`
/// (WORK-1).
pub fn ask_counted_visit(app: &mut App, cmds: &mut Commands) {
    work_msg(app, cmds, work::Msg::CountedVisit);
}

pub fn visit_counts(app: &App) -> bool {
    app.docs.visit_counts()
}

/// Start a visit for the note on screen; end the visit of the note we left.
pub fn sync_visit(app: &mut App, cmds: &mut Commands) {
    // The find panel stands over the note: no visit counts while it is open, unless a float
    // stands over it.
    use crate::core::app::overlays::Overlay;
    let hidden =
        app.overlays.has(Overlay::Find) && !app.overlays.over(Overlay::Float, Overlay::Find);
    let here = info::active_doc(app, app::Pass::Front)
        .cloned()
        .filter(|_| !hidden);
    work_msg(app, cmds, work::Msg::Follow(here));
}

/// A visit that counted moves the delta base to the text you just worked on.
pub fn end_visit(app: &mut App, cmds: &mut Commands) {
    work_msg(app, cmds, work::Msg::EndVisit);
}

/// Δ marks for the tree: files whose text differs from the last visit that counted.
pub fn mark_tree(app: &mut App, cmds: &mut Commands) {
    let known: Vec<(String, String)> = app
        .state
        .files
        .iter()
        .filter_map(|(rel, f)| f.seen.as_ref().map(|s| (rel.clone(), s.hash.clone())))
        .collect();
    let root = app.cfg.root.clone();
    library::mark(app, cmds, root, known);
}

// ----- delta -------------------------------------------------------------

/// The text the delta starts from, and a label for it.
pub fn delta_base(app: &App, pass: app::Pass) -> (String, String) {
    let (label, text) = delta_base_of(app);
    // The runtime reads git, and the text comes with a later message: until then the delta is
    // empty, not the whole document.
    let text = text.unwrap_or_else(|| note_text(app, pass).unwrap_or_default());
    (label, text)
}

/// What the delta compares with: a label, and the identity of the text, which is no hash of it
/// (BUDGET-1).
pub fn delta_label(app: &App) -> (String, u64) {
    let Some(path) = app.docs.library_view().current else {
        return ("no note".into(), 0);
    };
    let rel = info::rel(app, path);
    app.docs
        .delta_base_label(&rel, last_visit(app, &rel), worktree_base(app, &rel))
}

/// What the delta compares with: a label and the text. No text: the text of the note, while the
/// runtime reads git HEAD.
pub fn delta_base_of(app: &App) -> (String, Option<String>) {
    let Some(path) = app.docs.library_view().current else {
        return ("no note".into(), Some(String::new()));
    };
    let rel = info::rel(app, path);
    app.docs
        .delta_base_text(&rel, last_visit(app, &rel), worktree_base(app, &rel))
}

/// The last visit of `rel` that counted, as the state keeps it: its label, the identity of its
/// text, which is no hash of it (BUDGET-1), and its text (WORK-4).
fn last_visit<'a>(app: &'a App, rel: &str) -> Option<(String, u64, &'a str)> {
    let seen = app.state.files.get(rel).and_then(|f| f.seen.as_ref())?;
    Some((
        format!(
            "since your last visit · {}",
            seen.at.format("%a %-d %b %H:%M")
        ),
        ui::stamp(&seen.hash),
        seen.text.as_str(),
    ))
}

/// The checkout of the file `rel`, from the root: its worktree, or the main checkout (empty).
fn checkout_of(rel: &str) -> PathBuf {
    worktree::split(rel).map_or_else(PathBuf::new, |(wt, _)| wt.into())
}

/// The name of the base of the worktree changed view of the checkout of `rel`: the chosen one, or
/// the one that git counted from last; with neither, `main` for a worktree (FILES-96, FILES-97).
fn worktree_base(app: &App, rel: &str) -> Option<String> {
    let dir = checkout_of(rel);
    let worktree = (!dir.as_os_str().is_empty()).then(|| "main".to_string());
    app.docs.base_name(&dir).or(worktree)
}

/// The model asks for the open document in git HEAD, which the work takes while the delta pane
/// shows: once for a document, and again after each look at the disk.
pub(crate) fn ask_delta_head(app: &mut App, cmds: &mut Commands) {
    let Some(rel) = app.docs.library_view().current.map(|p| info::rel(app, p)) else {
        return;
    };
    ask_head_of(app, cmds, rel);
}

/// The work asks for the text of `rel` at the base of the delta, when it did not ask yet, in the
/// repository of zendo with the base of the worktree that the user chose for the checkout of the
/// file (WORK-14).
pub(crate) fn ask_head_of(app: &mut App, cmds: &mut Commands, rel: String) {
    let chosen = tree::base_of(app, cmds, checkout_of(&rel));
    work_msg(
        app,
        cmds,
        work::Msg::AskHead {
            rel,
            root: app.cfg.root.clone(),
            chosen,
        },
    );
}

pub fn toggle_delta(app: &mut App, cmds: &mut Commands) {
    work_msg(app, cmds, work::Msg::Toggle);
}

/// Open the chat with the delta attached to the next question.
pub fn ask_about_delta(app: &mut App, cmds: &mut Commands) {
    let Some(new) = note_text(app, app::Pass::Front) else {
        return;
    };
    let (label, old) = delta_base(app, app::Pass::Front);
    let rel = app
        .docs
        .library_view()
        .current
        .map(|p| info::rel(app, p))
        .unwrap_or_default();
    // The diff is a command (ASYNC-4): the chat gets the changes with its answer.
    let ask = Box::new(DeltaText {
        label,
        rel,
        old,
        new,
    });
    work_msg(app, cmds, work::Msg::AskChanges(ask));
}

/// The text `d` of the changes of the note, against `label`, came: the chat opens with them and
/// the default question about them (WORK-8).
fn delta_told(app: &mut App, cmds: &mut Commands, label: &str, d: &str) {
    events::agent_msg(
        app,
        cmds,
        agent::Msg::input(
            side_info::input_slot(app),
            ComposerMsg::Context(format!("Changes in this note ({label}):\n{d}")),
        ),
    );
    events::agent_msg(
        app,
        cmds,
        agent::Msg::input(
            side_info::input_slot(app),
            ComposerMsg::Default {
                question: DELTA_QUESTION.into(),
                about: "the changes",
            },
        ),
    );
    chat::open_panel(app, cmds);
}

/// A look at the disk may have changed the file of the delta in git: the next step asks for its
/// base again.
pub(crate) fn head_again(app: &mut App, cmds: &mut Commands) {
    work_msg(app, cmds, work::Msg::HeadAgain);
}

/// The user chose another base of a worktree: the delta reads its base again (WORK-16).
pub(crate) fn base_moved(app: &mut App, cmds: &mut Commands) {
    work_msg(app, cmds, work::Msg::BaseMoved);
}

/// The model lays the rows of each recap that a head of a note shows, before the fit lays the
/// heads: the note on the screen, in read mode and in write mode, and the note of the preview of
/// find, each at its width. The view takes the rows and renders none (VIEW-4, S81-121).
pub(crate) fn lay_recaps(app: &mut App, cmds: &mut Commands) {
    use crate::core::editor::Pass;
    if !app.state.show_recap {
        return;
    }
    let mut wanted: Vec<(PathBuf, usize)> = Vec::new();
    if let Some(note) = info::note_facts(app) {
        for pass in [Pass::Screen, Pass::Front] {
            let lay = ui::layout(app, pass);
            let read = ui::read_area(app, lay.note_area().unwrap_or_else(|| lay.main()))
                .1
                .width;
            let written = fit::written_column(app, pass).width;
            wanted
                .extend([read, written].map(|width| (note.path.to_path_buf(), usize::from(width))));
        }
    }
    let preview = app.docs.find_view().preview;
    let rows = preview.and_then(|p| {
        p.rows
            .map(|(kept, _)| (p.note.path.to_path_buf(), kept.width()))
    });
    wanted.extend(rows);
    let recaps: Vec<(String, usize)> = wanted
        .into_iter()
        .filter_map(|(path, width)| {
            app.state
                .files
                .get(&info::rel(app, &path))
                .and_then(|f| f.recap.as_ref())
                .map(|r| (r.text.clone(), width))
        })
        .collect();
    // The work lays the rows of each that it has not laid (COMP-3).
    if !recaps.is_empty() {
        work_msg(app, cmds, work::Msg::LayRecaps(recaps));
    }
}

/// A message of the work, through the docs group.
pub(crate) fn work_msg(app: &mut App, cmds: &mut Commands, msg: work::Msg) {
    files_apply::docs_msg(app, cmds, docs::Msg::Work(msg));
}

/// What the delta and the visit tell the root: the focus follows the pane, a command of the work
/// goes to the runtime in the order of the step, a visit that counted is kept, and the changes of
/// the note go to the chat (COMP-3).
pub(crate) fn work_said(app: &mut App, cmds: &mut Commands, out: work::Out) {
    use crate::core::work::Out;
    match out {
        Out::Open(open) => app.focus = if open { Focus::Delta } else { Focus::Note },
        Out::Do(ask) => cmds.push(app::Cmd::docs(ask)),
        Out::Ended {
            path,
            interactions,
            edited,
        } => visit_ended(app, cmds, &path, (interactions, edited)),
        Out::Cancel(ticket) => cmds.push(app::Cmd::Safe(app::SafeCmd::Cancel(Task::Head, ticket))),
        Out::Changes { label, diff } => delta_told(app, cmds, &label, &diff),
        Out::NoChanges => info::flash(app, "no changes to ask about"),
        Out::SyncVisit => sync_visit(app, cmds),
        Out::DiffWanted { path, key, width } => {
            app::delta::diff_wanted(app, cmds, path, key, width)
        }
        Out::CountedVisit(counted) => recap::recap_auto_of(app, cmds, counted),
    }
}

/// A visit of `path` that counted, with its scrolls and clicks and whether it edited, moves the
/// delta base to the text you just worked on (WORK-4).
fn visit_ended(
    app: &mut App,
    cmds: &mut Commands,
    path: &Path,
    (interactions, edited): (u32, bool),
) {
    let rel = info::rel(app, path);
    // The text of the document as the model has it: the file has it, or gets it with a
    // write that waits. A document that is gone, as after a delete, keeps no visit.
    let Some(text) = app.docs.body_of(path).map(str::to_string) else {
        return;
    };
    let f = app.state.file(&rel);
    f.visits += 1;
    f.interactions += interactions;
    if edited {
        f.edits += 1;
    }
    f.worked_at = Some(app.now.local);
    f.seen = Some(Snapshot {
        hash: fnv::hash(&text),
        text,
        at: app.now.local,
    });
    cmd::save_state(app, cmds);
    mark_tree(app, cmds);
    events::agent_msg(
        app,
        cmds,
        agent::Msg::Jobs(jobs::Msg::Recaps(recaps::Msg::Stir)),
    );
}

#[cfg(test)]
#[path = "work_said_tests.rs"]
mod said_tests;
