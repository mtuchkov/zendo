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

pub(crate) use image_names::{name_image, on_image_event};
pub(crate) use meta::ask_for_meta;
pub(crate) use meta::meta_said;
pub(crate) use names::{name_at, names_said};
pub(crate) use recap::{job_ended, recap_at, recap_done, recap_input, recap_tick, recaps_said};
pub(crate) use review::reviews_said;
pub use review::*;
pub(crate) use title::{title_on_close, titles_said};

use crate::agent::Cmd;
use crate::core::app::{App, Commands, Focus, Mode, RecapJob};
use crate::docs::delta;
use crate::docs::disk::RecapInput;
use crate::setup::state::{self, Recap, Snapshot};
use chrono::Local;
use std::time::Instant;

pub const RECAP_PREFIX: &str = "(recap) ";

/// The text of the note on screen, with unsaved edits.
pub fn note_text(app: &App, pass: crate::core::app::Pass) -> Option<String> {
    if app.docs.writer().seen(pass).mode() == Mode::Write
        && app.docs.writer().seen(pass).path() == app.docs.files().current()
    {
        return Some(format!(
            "{}\n",
            app.docs.writer().seen(pass).editor().text().trim_end()
        ));
    }
    crate::core::app::info::note(app).map(|n| n.body().to_string())
}

// ----- visits ------------------------------------------------------------

/// Count scrolls and clicks on the note on screen.
pub fn interact(app: &mut App, cmds: &mut Commands, n: u32) {
    sync_visit(app, cmds);
    work_msg(app, cmds, crate::core::work::Msg::Interact(n));
}

pub fn mark_edited(app: &mut App, cmds: &mut Commands) {
    sync_visit(app, cmds);
    work_msg(app, cmds, crate::core::work::Msg::Edited);
}

pub fn visit_counts(app: &App) -> bool {
    app.docs.work().visit_counts()
}

/// Start a visit for the note on screen; end the visit of the note we left.
pub fn sync_visit(app: &mut App, cmds: &mut Commands) {
    // The find panel stands over the note: no visit counts while it is open, unless a float
    // stands over it.
    use crate::core::app::overlays::Overlay;
    let hidden =
        app.overlays.has(Overlay::Find) && !app.overlays.over(Overlay::Float, Overlay::Find);
    let here = crate::core::app::info::active_doc(app, crate::core::app::Pass::Front)
        .cloned()
        .filter(|_| !hidden);
    if app.docs.work().visit_path() == here.as_deref() {
        return;
    }
    end_visit(app, cmds);
    work_msg(app, cmds, crate::core::work::Msg::StartVisit(here));
}

/// A visit that counted moves the delta base to the text you just worked on.
pub fn end_visit(app: &mut App, cmds: &mut Commands) {
    work_msg(app, cmds, crate::core::work::Msg::EndVisit);
}

/// Δ marks for the tree: files whose text differs from the last visit that counted.
pub fn mark_tree(app: &mut App, cmds: &mut Commands) {
    let known: Vec<(String, String)> = app
        .state
        .files
        .iter()
        .filter_map(|(rel, f)| f.seen.as_ref().map(|s| (rel.clone(), s.hash.clone())))
        .collect();
    let mark = crate::core::app::FilesMsg::Mark {
        root: app.cfg.root.clone(),
        known,
    };
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Files(mark));
}

// ----- delta -------------------------------------------------------------

/// The text the delta starts from, and a label for it.
pub fn delta_base(app: &App, pass: crate::core::app::Pass) -> (String, String) {
    let (label, text, _) = delta_base_of(app);
    // The runtime reads git, and the text comes with a later message: until then the delta is
    // empty, not the whole document.
    let text = text.map_or_else(|| note_text(app, pass).unwrap_or_default(), str::to_string);
    (label, text)
}

/// What the delta compares with: a label, the text, and the identity of the text, which is no hash
/// of it (BUDGET-1). No text: the text of the note, while the runtime reads git HEAD.
pub fn delta_base_of(app: &App) -> (String, Option<&str>, u64) {
    let Some(path) = app.docs.files().current() else {
        return ("no note".into(), Some(""), 0);
    };
    let rel = crate::core::app::info::rel(app, path);
    let visit = || {
        let seen = app.state.files.get(&rel).and_then(|f| f.seen.as_ref())?;
        Some((
            format!(
                "since your last visit · {}",
                seen.at.format("%a %-d %b %H:%M")
            ),
            Some(seen.text.as_str()),
            crate::core::ui::stamp(&seen.hash),
        ))
    };
    app.docs
        .work()
        .base_of(&rel, visit, || worktree_base(app, &rel))
}

/// The checkout of the file `rel`, from the root: its worktree, or the main checkout (empty).
fn checkout_of(rel: &str) -> std::path::PathBuf {
    crate::docs::tree::worktree::split(rel)
        .map_or_else(std::path::PathBuf::new, |(wt, _)| wt.into())
}

/// The name of the base of the worktree changed view of the checkout of `rel`: the chosen one, or
/// the one that git counted from last; with neither, `main` for a worktree (FILES-96, FILES-97).
fn worktree_base(app: &App, rel: &str) -> Option<String> {
    let dir = checkout_of(rel);
    let worktree = (!dir.as_os_str().is_empty()).then_some("main");
    app.docs
        .files()
        .tree()
        .base_name(&dir)
        .or(worktree)
        .map(str::to_string)
}

/// While the delta pane shows, the model asks for the open document in git HEAD: once for a
/// document, and again after each look at the disk.
pub(crate) fn ask_delta_head(app: &mut App, cmds: &mut Commands) {
    if !app.docs.work_view().open {
        return;
    }
    let Some(rel) = app
        .docs
        .files()
        .current()
        .map(|p| crate::core::app::info::rel(app, p))
    else {
        return;
    };
    ask_head_of(app, cmds, rel);
}

/// The work asks for the text of `rel` at the base of the delta, when it did not ask yet, in the
/// repository of zendo with the base of the worktree that the user chose for the checkout of the
/// file (WORK-14).
pub(crate) fn ask_head_of(app: &mut App, cmds: &mut Commands, rel: String) {
    let chosen = app
        .docs
        .files()
        .tree()
        .base_of(&checkout_of(&rel))
        .map(str::to_string);
    work_msg(
        app,
        cmds,
        crate::core::work::Msg::AskHead {
            rel,
            root: app.cfg.root.clone(),
            chosen,
        },
    );
}

pub fn toggle_delta(app: &mut App, cmds: &mut Commands) {
    work_msg(app, cmds, crate::core::work::Msg::Toggle);
}

/// Open the chat with the delta attached to the next question.
pub fn ask_about_delta(app: &mut App, cmds: &mut Commands) {
    let Some(new) = note_text(app, crate::core::app::Pass::Front) else {
        return;
    };
    let (label, old) = delta_base(app, crate::core::app::Pass::Front);
    let rel = app
        .docs
        .files()
        .current()
        .map(|p| crate::core::app::info::rel(app, p))
        .unwrap_or_default();
    // The diff is a command (ASYNC-4): the chat gets the changes with its answer.
    let ask = Box::new(crate::text::decor::DeltaText {
        label,
        rel,
        old,
        new,
    });
    work_msg(app, cmds, crate::core::work::Msg::AskChanges(ask));
}

/// The text `d` of the changes of the note, against `label`, came: the chat opens with them and
/// the default question about them (WORK-8).
fn delta_told(app: &mut App, cmds: &mut Commands, label: &str, d: &str) {
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Input {
            session: crate::core::app::side_info::input_slot(app),
            msg: crate::core::app::ComposerMsg::Context(format!(
                "Changes in this note ({label}):\n{d}"
            )),
        },
    );
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Input {
            session: crate::core::app::side_info::input_slot(app),
            msg: crate::core::app::ComposerMsg::Default {
                question: crate::core::app::DELTA_QUESTION.into(),
                about: "the changes",
            },
        },
    );
    crate::core::app::chat::open_panel(app, cmds);
}

/// A look at the disk may have changed the file of the delta in git: the next step asks for its
/// base again.
pub(crate) fn head_again(app: &mut App, cmds: &mut Commands) {
    work_msg(app, cmds, crate::core::work::Msg::HeadAgain);
}

/// The user chose another base of a worktree: the delta reads its base again (WORK-16).
pub(crate) fn base_moved(app: &mut App, cmds: &mut Commands) {
    work_msg(app, cmds, crate::core::work::Msg::BaseMoved);
}

/// The model lays the rows of each recap that a head of a note shows, before the fit lays the
/// heads: the note on the screen, in read mode and in write mode, and the note of the preview of
/// find, each at its width. The view takes the rows and renders none (VIEW-4, S81-121).
pub(crate) fn lay_recaps(app: &mut App, cmds: &mut Commands) {
    use crate::core::editor::Pass;
    if !app.state.show_recap {
        return;
    }
    let mut wanted: Vec<(std::path::PathBuf, usize)> = Vec::new();
    if let Some(note) = crate::core::app::info::note(app) {
        for pass in [Pass::Screen, Pass::Front] {
            let lay = crate::core::ui::layout(app, pass);
            let read =
                crate::core::ui::read_area(app, lay.note_area().unwrap_or_else(|| lay.main()))
                    .1
                    .width;
            let written = crate::core::app::fit::written_column(app, pass).width;
            wanted.extend([read, written].map(|width| (note.path.clone(), usize::from(width))));
        }
    }
    let find = app.docs.files().find();
    wanted.extend(
        find.preview()
            .zip(find.preview_rows())
            .map(|(note, (kept, _))| (note.path.clone(), kept.width())),
    );
    let texts: Vec<(String, usize)> = wanted
        .into_iter()
        .filter_map(|(path, width)| {
            app.state
                .files
                .get(&crate::core::app::info::rel(app, &path))
                .and_then(|f| f.recap.as_ref())
                .map(|r| (r.text.clone(), width))
        })
        .filter(|(text, width)| app.docs.work().recap_rows(text, *width).is_none())
        .collect();
    for (text, width) in texts {
        work_msg(app, cmds, crate::core::work::Msg::LayRecap { text, width });
    }
}

/// A message of the work, through the docs group.
pub(crate) fn work_msg(app: &mut App, cmds: &mut Commands, msg: crate::core::work::Msg) {
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Work(msg));
}

/// What the delta and the visit tell the root: the focus follows the pane, a command of the work
/// goes to the runtime in the order of the step, a visit that counted is kept, and the changes of
/// the note go to the chat (COMP-3).
pub(crate) fn work_said(app: &mut App, cmds: &mut Commands, out: crate::core::work::Out) {
    use crate::core::work::Out;
    match out {
        Out::Open(open) => app.focus = if open { Focus::Delta } else { Focus::Note },
        Out::Do(ask) => cmds.push(crate::core::app::Cmd::Docs(crate::core::docs::Cmd::Work(
            ask,
        ))),
        Out::Ended {
            path,
            interactions,
            edited,
        } => visit_ended(app, cmds, &path, (interactions, edited)),
        Out::Cancel(ticket) => cmds.push(crate::core::app::Cmd::Cancel(
            crate::core::app::Task::Head,
            ticket,
        )),
        Out::Changes { label, diff } => delta_told(app, cmds, &label, &diff),
        Out::NoChanges => crate::core::app::info::flash(app, "no changes to ask about"),
    }
}

/// A visit of `path` that counted, with its scrolls and clicks and whether it edited, moves the
/// delta base to the text you just worked on (WORK-4).
fn visit_ended(
    app: &mut App,
    cmds: &mut Commands,
    path: &std::path::Path,
    (interactions, edited): (u32, bool),
) {
    let rel = crate::core::app::info::rel(app, path);
    // The text of the document as the model has it: the file has it, or gets it with a
    // write that waits. A document that is gone, as after a delete, keeps no visit.
    let Some(text) = app.docs.files().body_of(path).map(str::to_string) else {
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
        hash: state::hash(&text),
        text,
        at: app.now.local,
    });
    crate::core::app::cmd::save_state(app, cmds);
    mark_tree(app, cmds);
    crate::core::app::events::agent_msg(
        app,
        cmds,
        crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Recaps(
            crate::core::recaps::Msg::Stir,
        )),
    );
}

#[cfg(test)]
#[path = "work_said_tests.rs"]
mod said_tests;
