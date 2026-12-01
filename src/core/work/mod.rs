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
pub(crate) use recap::{job_ended, recap_at, recap_done, recap_input, recap_tick, recaps_said};
pub(crate) use meta::meta_said;
pub(crate) use review::reviews_said;
pub use review::*;
pub(crate) use title::{title_on_close, titles_said};

use crate::agent::Cmd;
use crate::app::{App, Base, ENGAGED, Focus, Mode, RecapJob};
use crate::docs::delta;
use crate::docs::disk::RecapInput;
use crate::setup::state::{self, Recap, Snapshot};
use chrono::Local;
use std::time::Instant;

pub const RECAP_PREFIX: &str = "(recap) ";

impl App {
    /// The text of the note on screen, with unsaved edits.
    pub fn note_text(&self) -> Option<String> {
        if self.docs.writer.mode() == Mode::Write && self.docs.writer.path() == self.docs.files.current() {
            return Some(format!("{}\n", self.docs.writer.editor().text().trim_end()));
        }
        self.note().map(|n| n.body.clone())
    }

    // ----- visits ------------------------------------------------------------

    /// Count scrolls and clicks on the note on screen.
    pub fn interact(&mut self, n: u32) {
        self.sync_visit();
        crate::app::files_apply::docs_msg(self, crate::core::docs::Msg::Work(crate::app::WorkMsg::Interact(n)));
    }

    pub fn mark_edited(&mut self) {
        self.sync_visit();
        crate::app::files_apply::docs_msg(self, crate::core::docs::Msg::Work(crate::app::WorkMsg::Edited));
    }

    pub fn visit_counts(&self) -> bool {
        self.docs.work.visit_counts()
    }

    /// Start a visit for the note on screen; end the visit of the note we left.
    pub fn sync_visit(&mut self) {
        // The find panel stands over the note: no visit counts while it is open, unless a float
        // stands over it.
        use crate::app::overlays::Overlay;
        let hidden = self.overlays.has(Overlay::Find) && !self.overlays.over(Overlay::Float, Overlay::Find);
        let here = crate::app::info::active_doc(self).cloned().filter(|_| !hidden);
        if self.docs.work.visit().map(|v| &v.path) == here.as_ref() {
            return;
        }
        self.end_visit();
        crate::app::files_apply::docs_msg(self, crate::core::docs::Msg::Work(crate::app::WorkMsg::StartVisit(here)));
    }

    /// A visit that counted moves the delta base to the text you just worked on.
    pub fn end_visit(&mut self) {
        crate::app::files_apply::docs_msg(self, crate::core::docs::Msg::Work(crate::app::WorkMsg::EndVisit));
    }

    /// Δ marks for the tree: files whose text differs from the last visit that counted.
    pub fn mark_tree(&mut self) {
        let known: Vec<(String, String)> = self.state.files.iter().filter_map(|(rel, f)| f.seen.as_ref().map(|s| (rel.clone(), s.hash.clone()))).collect();
        self.out.push(crate::app::Cmd::HashFiles { root: self.cfg.root.clone(), known });
    }

    // ----- delta -------------------------------------------------------------

    /// The text the delta starts from, and a label for it.
    pub fn delta_base(&self) -> (String, String) {
        let Some(path) = self.docs.files.current() else { return ("no note".into(), String::new()) };
        let rel = self.rel(path);
        if self.docs.work.base() == Base::LastVisit
            && let Some(s) = self.state.files.get(&rel).and_then(|f| f.seen.as_ref()) {
                return (format!("since your last visit · {}", s.at.format("%a %-d %b %H:%M")), s.text.clone());
            }
        let label = if self.docs.work.base() == Base::LastVisit { "vs git HEAD (no visit saved yet)" } else { "vs git HEAD" };
        match self.docs.work.head_of(&rel) {
            Some(Some(text)) => (label.into(), text.clone()),
            Some(None) => (format!("{label} · new file"), String::new()),
            // The runtime reads git, and the text comes with a later message: until then the
            // delta is empty, not the whole document.
            None => (label.into(), self.note_text().unwrap_or_default()),
        }
    }

    /// While the delta pane shows, the model asks for the open document in git HEAD: once for a
    /// document, and again after each look at the disk.
    pub(crate) fn ask_delta_head(&mut self) {
        if !self.docs.work.delta_open() {
            return;
        }
        let Some(rel) = self.docs.files.current().map(|p| self.rel(p)) else { return };
        crate::app::files_apply::docs_msg(self, crate::core::docs::Msg::Work(crate::app::WorkMsg::AskHead(rel)));
    }

    pub fn toggle_delta(&mut self) {
        crate::app::files_apply::docs_msg(self, crate::core::docs::Msg::Work(crate::app::WorkMsg::Toggle));
    }

    /// Open the chat with the delta attached to the next question.
    pub fn ask_about_delta(&mut self) {
        let Some(new) = self.note_text() else { return };
        let (label, old) = self.delta_base();
        let rel = self.docs.files.current().map(|p| self.rel(p)).unwrap_or_default();
        let d = delta::unified(&old, &new, &rel);
        if d.trim().is_empty() {
            self.flash("no changes to ask about");
            return;
        }
        crate::app::events::agent_msg(self, crate::core::agent::Msg::Input { session: self.state.session, msg: crate::app::ComposerMsg::Context(format!("Changes in this note ({label}):\n{d}")) });
        crate::app::events::agent_msg(self, crate::core::agent::Msg::Input { session: self.state.session, msg: crate::app::ComposerMsg::Default { question: crate::app::DELTA_QUESTION.into(), about: "the changes" } });
        self.open_panel();
    }

    // ----- recaps ------------------------------------------------------------
}

#[cfg(test)]
#[path = "said_tests.rs"]
mod said_tests;

/// What the delta and the visit tell the root: the focus follows the pane, the runtime reads the
/// text in git HEAD, a visit that ended is kept (COMP-3).
pub(crate) fn work_said(app: &mut App, out: crate::app::WorkOut) {
    use crate::app::WorkOut;
    match out {
        WorkOut::Open(open) => app.focus = if open { Focus::Delta } else { Focus::Note },
        WorkOut::Head { rel, ticket } => {
            let source = crate::docs::disk::Source::Head { root: app.cfg.root.clone(), rel: rel.clone() };
            app.out.push(crate::app::Cmd::Read { why: crate::app::Why::DeltaHead(rel, ticket), source });
        }
        WorkOut::Ended(v) => visit_ended(app, v),
    }
}

/// A visit that counted moves the delta base to the text you just worked on.
fn visit_ended(app: &mut App, v: crate::app::Visit) {
    if !(v.edited || v.interactions >= ENGAGED) {
        return;
    }
    let rel = app.rel(&v.path);
    // The text of the document as the model has it: the file has it, or gets it with a
    // write that waits. A document that is gone, as after a delete, keeps no visit.
    let Some(text) = app.docs.files.body_of(&v.path).map(str::to_string) else { return };
    let f = app.state.file(&rel);
    f.visits += 1;
    f.interactions += v.interactions;
    if v.edited {
        f.edits += 1;
    }
    f.worked_at = Some(app.now.local);
    f.seen = Some(Snapshot { hash: state::hash(&text), text, at: app.now.local });
    crate::app::cmd::save_state(app);
    app.mark_tree();
    crate::app::events::agent_msg(app, crate::core::agent::Msg::Jobs(crate::core::jobs::Msg::Recaps(crate::core::recaps::Msg::Stir)));
}
