//! Work on files: visits that count, delta bases, and recaps Claude writes when idle.

mod image_names;
mod meta;
mod names;
mod recap;
mod review;
mod title;

pub use image_names::{IMAGE_PREFIX, image_name};
pub use meta::*;
pub use names::{Asked, pick};
pub use review::*;
pub use title::{TitleJob, Titling, body_of, ripe, with_title};

use crate::agent::Cmd;
use crate::app::{App, Base, ENGAGED, Focus, Mode, RecapJob};
use crate::docs::delta;
use crate::setup::state::{self, Recap, Snapshot};
use chrono::Local;
use std::time::{Duration, Instant};

pub const RECAP_PREFIX: &str = "(recap) ";

impl App {
    /// The text of the note on screen, with unsaved edits.
    pub fn note_text(&self) -> Option<String> {
        if self.mode == Mode::Write && self.writer.path() == self.files.current() {
            return Some(format!("{}\n", self.writer.editor().text().trim_end()));
        }
        self.note().map(|n| n.body.clone())
    }

    // ----- visits ------------------------------------------------------------

    /// Count scrolls and clicks on the note on screen.
    pub fn interact(&mut self, n: u32) {
        self.sync_visit();
        self.work.interact(n);
    }

    pub fn mark_edited(&mut self) {
        self.sync_visit();
        self.work.mark_edited();
    }

    pub fn visit_counts(&self) -> bool {
        self.work.visit_counts()
    }

    /// Start a visit for the note on screen; end the visit of the note we left.
    pub fn sync_visit(&mut self) {
        let here = match self.mode {
            Mode::Read | Mode::Write | Mode::Theme | Mode::Help => self.files.current().cloned(),
            _ => None,
        };
        if self.work.visit().map(|v| &v.path) == here.as_ref() {
            return;
        }
        self.end_visit();
        self.work.start_visit(here);
    }

    /// A visit that counted moves the delta base to the text you just worked on.
    pub fn end_visit(&mut self) {
        let Some(v) = self.work.take_visit() else { return };
        if !(v.edited || v.interactions >= ENGAGED) {
            return;
        }
        let rel = self.rel(&v.path);
        let text = std::fs::read_to_string(&v.path).unwrap_or_default();
        let f = self.state.file(&rel);
        f.visits += 1;
        f.interactions += v.interactions;
        if v.edited {
            f.edits += 1;
        }
        f.worked_at = Some(self.now.local);
        f.seen = Some(Snapshot { hash: state::hash(&text), text, at: self.now.local });
        self.save_state();
        self.mark_tree();
    }

    /// Δ marks for the tree: files whose text differs from the last visit that counted.
    pub fn mark_tree(&mut self) {
        let known: Vec<(String, String)> = self.state.files.iter().filter_map(|(rel, f)| f.seen.as_ref().map(|s| (rel.clone(), s.hash.clone()))).collect();
        self.out.push(crate::app::Cmd::HashFiles { root: self.cfg.root.clone(), known });
    }

    // ----- delta -------------------------------------------------------------

    pub fn git_head(&self, rel: &str) -> Option<String> {
        // A file of a worktree: the HEAD of the worktree (FILES-34).
        let (dir, rel) = match crate::docs::tree::worktree::split(rel) {
            Some((wt, rest)) => (self.cfg.root.join(wt), rest),
            None => (self.cfg.root.clone(), rel),
        };
        let out = std::process::Command::new("git")
            .args(["show", &format!("HEAD:{rel}")])
            .current_dir(dir)
            .stderr(std::process::Stdio::null())
            .output()
            .ok()?;
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
    }

    /// The text the delta starts from, and a label for it.
    pub fn delta_base(&self) -> (String, String) {
        let Some(path) = self.files.current() else { return ("no note".into(), String::new()) };
        let rel = self.rel(path);
        if self.work.base() == Base::LastVisit
            && let Some(s) = self.state.files.get(&rel).and_then(|f| f.seen.as_ref()) {
                return (format!("since your last visit · {}", s.at.format("%a %-d %b %H:%M")), s.text.clone());
            }
        let label = if self.work.base() == Base::LastVisit { "vs git HEAD (no visit saved yet)" } else { "vs git HEAD" };
        match self.work.head_of(&rel) {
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
        if !self.work.delta_open() {
            return;
        }
        let Some(rel) = self.files.current().map(|p| self.rel(p)) else { return };
        if let Some(ticket) = self.work.ask_head(&rel) {
            let source = crate::docs::disk::Source::Head { root: self.cfg.root.clone(), rel: rel.clone() };
            self.out.push(crate::app::Cmd::Read { why: crate::app::Why::DeltaHead(rel), ticket, source });
        }
    }

    pub fn toggle_delta(&mut self) {
        self.focus = if self.work.toggle_delta() { Focus::Delta } else { Focus::Note };
        self.make_room_for_delta();
    }

    /// The delta is open but the panes do not all fit beside the file tree: the tree closes.
    pub fn make_room_for_delta(&mut self) {
        let width: u16 = self.frame.pane_rects().iter().map(|(_, r)| r.width).sum();
        if !self.work.delta_open() || !self.state.tree || width == 0 {
            return;
        }
        let wanted = crate::ui::panes(self, u16::MAX);
        let need: u16 = wanted.iter().map(|p| if *p == Focus::Note { 50 } else { crate::ui::pane_width(self, *p, width) }).sum();
        if need <= width {
            return;
        }
        self.state.tree = false;
        self.save_state();
        if self.focus == Focus::Tree {
            self.focus = Focus::Note;
        }
    }

    /// Open the chat with the delta attached to the next question.
    pub fn ask_about_delta(&mut self) {
        let Some(new) = self.note_text() else { return };
        let (label, old) = self.delta_base();
        let rel = self.files.current().map(|p| self.rel(p)).unwrap_or_default();
        let d = delta::unified(&old, &new, &rel);
        if d.trim().is_empty() {
            self.flash("no changes to ask about");
            return;
        }
        self.composer_mut().set_context(format!("Changes in this note ({label}):\n{d}"));
        self.composer_mut().set_default(crate::app::DELTA_QUESTION.into(), "the changes");
        self.open_panel();
    }

    // ----- recaps ------------------------------------------------------------

}


#[cfg(test)]
#[path = "meta_tests.rs"]
mod meta_tests;
