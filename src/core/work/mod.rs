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
    let work = app.docs.work();
    let (label, text) = base_text(base_label(app, &rel), work.head_of(&rel), work.head_said(&rel));
    (label, text, work.head_reads())
}

/// The label and the text of the base: a file that the base does not have is a new file; a read
/// that failed gives the note against itself, and no new file (WORK-17). No text yet: none.
fn base_text<'a>(label: String, text: Option<&'a Option<String>>, said: Option<&crate::docs::tree::base::BaseSaid>) -> (String, Option<&'a str>) {
    match text {
        Some(Some(text)) => (label, Some(text)),
        Some(None) if said.is_some_and(|s| s.unread.is_some()) => (label, None),
        Some(None) => (format!("{label} · new file"), Some("")),
        None => (label, None),
    }
}

/// The name of the base at the top of the delta (WORK-15).
fn base_label(app: &App, rel: &str) -> String {
    let said = app.docs.work().head_said(rel);
    let name = said.and_then(|s| s.base.clone()).or_else(|| worktree_base(app, rel));
    label_of(app.docs.work().base(), name, said)
}

/// The label of the base `base`, with the name of the base of the worktree `name`: a base that was
/// not read says why, for every base; with no base of the worktree to find, git HEAD and why
/// (WORK-15, WORK-17).
fn label_of(base: Base, name: Option<String>, said: Option<&crate::docs::tree::base::BaseSaid>) -> String {
    let shown = match base {
        Base::LastVisit | Base::GitHead => "git HEAD".to_string(),
        Base::Worktree => name.map_or_else(|| "worktree base".into(), |n| format!("worktree base {n}")),
        other => other.name().to_string(),
    };
    match (base, said.and_then(|s| s.unread.as_deref()), said.and_then(|s| s.missing.as_deref())) {
        (_, Some(why), _) => format!("vs {shown} · not read: {why}"),
        (Base::LastVisit, ..) => "vs git HEAD (no visit saved yet)".into(),
        (Base::Worktree, _, Some(why)) => format!("vs git HEAD (no worktree base: {why})"),
        _ => format!("vs {shown}"),
    }
}

/// The text of `rel` at the base of the delta came for the read `ticket` (WORK-14, WORK-17).
pub(crate) fn head_read(app: &mut App, cmds: &mut crate::core::app::Commands, (rel, ticket): (String, crate::core::app::Ticket), read: crate::docs::tree::base::AtBase) {
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Work(crate::core::app::WorkMsg::HeadRead { ticket, rel, read }));
}

/// The checkout of the file `rel`, from the root: its worktree, or the main checkout (empty).
fn checkout_of(rel: &str) -> std::path::PathBuf {
    crate::docs::tree::worktree::split(rel).map_or_else(std::path::PathBuf::new, |(wt, _)| wt.into())
}

/// The name of the base of the worktree changed view of the checkout of `rel`: the chosen one, or
/// the one that git counted from last; with neither, `main` for a worktree (FILES-96, FILES-97).
fn worktree_base(app: &App, rel: &str) -> Option<String> {
    let dir = checkout_of(rel);
    let worktree = (!dir.as_os_str().is_empty()).then_some("main");
    app.docs.files().tree().base_name(&dir).or(worktree).map(str::to_string)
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
            let source = head_source(app, &rel, commit);
            cmds.push(crate::core::app::Cmd::Read { why: crate::core::app::Why::DeltaHead(rel, ticket), source });
        }
        WorkOut::Ended(v) => visit_ended(app, cmds, v),
        WorkOut::Cancel(ticket) => cmds.push(crate::core::app::Cmd::Cancel(crate::core::app::Task::Head, ticket)),
    }
}

/// Where the text of `rel` in `commit` comes from: git HEAD, a branch, or the merge base of HEAD
/// and the base of the worktree that the user chose for the checkout of the file (WORK-6, WORK-14).
/// A file of a worktree is read in its worktree, which shares the branches of the repository.
fn head_source(app: &App, rel: &str, commit: Base) -> crate::docs::disk::Source {
    use crate::docs::{disk::Source, tree::base::Rev};
    let root = app.cfg.root.clone();
    let rev = match commit {
        Base::Worktree => Rev::MergeBase(app.docs.files().tree().base_of(&checkout_of(rel)).map(str::to_string)),
        Base::Main => Rev::Branch("main".into()),
        Base::OriginMain => Rev::Branch("origin/main".into()),
        Base::LastVisit | Base::GitHead => return Source::Head { root, rel: rel.to_string() },
    };
    Source::At { root, rel: rel.to_string(), rev }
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
