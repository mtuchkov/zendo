//! Work on files: visits that count, delta bases, and recaps Claude writes when idle.

mod image_names;
mod meta;
pub mod names;
pub mod recap;
pub mod review;
mod title;

pub(crate) use image_names::{name_image, on_image_event};
pub(crate) use meta::ask_for_meta;
pub(crate) use names::{name_at, names_said};
pub(crate) use recap::{job_ended, lay_recaps, recap_at, recap_done, recap_input, recap_tick, recaps_said};
pub(crate) use meta::meta_said;
pub(crate) use review::reviews_said;
pub use review::*;
pub(crate) use title::{title_on_close, titles_said};

use crate::agent::Cmd;
use crate::core::app::{App, Base, ENGAGED, Focus, Mode, RecapJob};
use crate::docs::delta;
use crate::docs::disk::RecapInput;
use crate::setup::state::{self, Recap, Snapshot};
use chrono::Local;
use std::time::Instant;

pub const RECAP_PREFIX: &str = "(recap) ";

/// The text of the note on screen, with unsaved edits.
pub fn note_text(app: &App, pass: crate::core::app::Pass) -> Option<String> {
    if app.docs.writer().seen(pass).mode() == Mode::Write && app.docs.writer().seen(pass).path() == app.docs.files().current() {
        return Some(format!("{}\n", app.docs.writer().seen(pass).editor().text().trim_end()));
    }
    crate::core::app::info::note(app).map(|n| n.body().to_string())
}

// ----- visits ------------------------------------------------------------

/// Count scrolls and clicks on the note on screen.
pub fn interact(app: &mut App, cmds: &mut crate::core::app::Commands, n: u32) {
    sync_visit(app, cmds);
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Work(crate::core::app::WorkMsg::Interact(n)));
}

pub fn mark_edited(app: &mut App, cmds: &mut crate::core::app::Commands) {
    sync_visit(app, cmds);
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Work(crate::core::app::WorkMsg::Edited));
}

pub fn visit_counts(app: &App) -> bool {
    app.docs.work().visit_counts()
}

/// Start a visit for the note on screen; end the visit of the note we left.
pub fn sync_visit(app: &mut App, cmds: &mut crate::core::app::Commands) {
    // The find panel stands over the note: no visit counts while it is open, unless a float
    // stands over it.
    use crate::core::app::overlays::Overlay;
    let hidden = app.overlays.has(Overlay::Find) && !app.overlays.over(Overlay::Float, Overlay::Find);
    let here = crate::core::app::info::active_doc(app, crate::core::app::Pass::Front).cloned().filter(|_| !hidden);
    if app.docs.work().visit().map(|v| &v.path) == here.as_ref() {
        return;
    }
    end_visit(app, cmds);
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Work(crate::core::app::WorkMsg::StartVisit(here)));
}

/// A visit that counted moves the delta base to the text you just worked on.
pub fn end_visit(app: &mut App, cmds: &mut crate::core::app::Commands) {
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Work(crate::core::app::WorkMsg::EndVisit));
}

/// Δ marks for the tree: files whose text differs from the last visit that counted.
pub fn mark_tree(app: &mut App, cmds: &mut crate::core::app::Commands) {
    let known: Vec<(String, String)> = app.state.files.iter().filter_map(|(rel, f)| f.seen.as_ref().map(|s| (rel.clone(), s.hash.clone()))).collect();
    let mark = crate::core::app::FilesMsg::Mark { root: app.cfg.root.clone(), known };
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
    let Some(path) = app.docs.files().current() else { return ("no note".into(), Some(""), 0) };
    let rel = crate::core::app::info::rel(app, path);
    if app.docs.work().base() == Base::LastVisit
        && let Some(s) = app.state.files.get(&rel).and_then(|f| f.seen.as_ref())
    {
        return (format!("since your last visit · {}", s.at.format("%a %-d %b %H:%M")), Some(&s.text), crate::core::ui::stamp(&s.hash));
    }
    let label = match app.docs.work().base() {
        Base::LastVisit => "vs git HEAD (no visit saved yet)",
        Base::GitHead => "vs git HEAD",
        Base::Main => "vs main",
    };
    let read = app.docs.work().head_reads();
    match app.docs.work().head_of(&rel) {
        Some(Some(text)) => (label.into(), Some(text), read),
        Some(None) => (format!("{label} · new file"), Some(""), read),
        None => (label.into(), None, read),
    }
}

/// While the delta pane shows, the model asks for the open document in git HEAD: once for a
/// document, and again after each look at the disk.
pub(crate) fn ask_delta_head(app: &mut App, cmds: &mut crate::core::app::Commands) {
    if !app.docs.work().delta_open() {
        return;
    }
    let Some(rel) = app.docs.files().current().map(|p| crate::core::app::info::rel(app, p)) else { return };
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Work(crate::core::app::WorkMsg::AskHead(rel)));
}

pub fn toggle_delta(app: &mut App, cmds: &mut crate::core::app::Commands) {
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Work(crate::core::app::WorkMsg::Toggle));
}

/// Open the chat with the delta attached to the next question.
pub fn ask_about_delta(app: &mut App, cmds: &mut crate::core::app::Commands) {
    let Some(new) = note_text(app, crate::core::app::Pass::Front) else { return };
    let (label, old) = delta_base(app, crate::core::app::Pass::Front);
    let rel = app.docs.files().current().map(|p| crate::core::app::info::rel(app, p)).unwrap_or_default();
    // The diff is a command (ASYNC-4): the chat gets the changes with its answer.
    cmds.push(crate::core::app::Cmd::DeltaText(Box::new(crate::text::decor::DeltaText { label, rel, old, new })));
}

/// The text `d` of the changes of the note, against `label`, came: the chat opens with them and
/// the default question about them (WORK-8).
pub(crate) fn delta_told(app: &mut App, cmds: &mut crate::core::app::Commands, label: &str, d: &str) {
    if d.trim().is_empty() {
        crate::core::app::info::flash(app, "no changes to ask about");
        return;
    }
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Input { session: crate::core::app::side_info::input_slot(app), msg: crate::core::app::ComposerMsg::Context(format!("Changes in this note ({label}):\n{d}")) });
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Input { session: crate::core::app::side_info::input_slot(app), msg: crate::core::app::ComposerMsg::Default { question: crate::core::app::DELTA_QUESTION.into(), about: "the changes" } });
    crate::core::app::chat::open_panel(app, cmds);
}

// ----- recaps ------------------------------------------------------------

#[cfg(test)]
#[path = "said_tests.rs"]
mod said_tests;

/// What the delta and the visit tell the root: the focus follows the pane, the runtime reads the
/// text in git HEAD, a visit that ended is kept (COMP-3).
pub(crate) fn work_said(app: &mut App, cmds: &mut crate::core::app::Commands, out: crate::core::app::WorkOut) {
    use crate::core::app::WorkOut;
    match out {
        WorkOut::Open(open) => app.focus = if open { Focus::Delta } else { Focus::Note },
        WorkOut::Head { rel, ticket, commit } => {
            let source = head_source(app.cfg.root.clone(), &rel, commit);
            cmds.push(crate::core::app::Cmd::Read { why: crate::core::app::Why::DeltaHead(rel, ticket), source });
        }
        WorkOut::Ended(v) => visit_ended(app, cmds, v),
        WorkOut::Cancel(ticket) => cmds.push(crate::core::app::Cmd::Cancel(crate::core::app::Task::Head, ticket)),
    }
}

/// Where the text of `rel` in `commit` comes from. A worktree shares the branches of the
/// repository: its file in `main` is the file without the folder of the worktree (WORK-6).
fn head_source(root: std::path::PathBuf, rel: &str, commit: Base) -> crate::docs::disk::Source {
    use crate::docs::disk::Source;
    if commit != Base::Main {
        return Source::Head { root, rel: rel.to_string() };
    }
    let doc = crate::docs::tree::worktree::split(rel).map_or(rel, |(_, rest)| rest);
    Source::Main { root, doc: doc.to_string() }
}

/// A visit that counted moves the delta base to the text you just worked on.
fn visit_ended(app: &mut App, cmds: &mut crate::core::app::Commands, v: crate::core::app::Visit) {
    if !(v.edited || v.interactions >= ENGAGED) {
        return;
    }
    let rel = crate::core::app::info::rel(app, &v.path);
    // The text of the document as the model has it: the file has it, or gets it with a
    // write that waits. A document that is gone, as after a delete, keeps no visit.
    let Some(text) = app.docs.files().body_of(&v.path).map(str::to_string) else { return };
    let f = app.state.file(&rel);
    f.visits += 1;
    f.interactions += v.interactions;
    if v.edited {
        f.edits += 1;
    }
    f.worked_at = Some(app.now.local);
    f.seen = Some(Snapshot { hash: state::hash(&text), text, at: app.now.local });
    crate::core::app::cmd::save_state(app, cmds);
    mark_tree(app, cmds);
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Recaps(crate::core::recaps::Msg::Stir)));
}
