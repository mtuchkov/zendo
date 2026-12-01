//! The work on a document: the delta and its base, the visit that counts, and the jobs that the
//! agent does in the background: recaps and reviews (ADR 0008). The work does not see the app.
use super::{Base, ENGAGED, Latest, RecapJob, Ticket, Visit};
use crate::core::meta::Metadata;
use crate::core::recaps::Recaps;
use crate::core::reviews::Reviews;
use std::path::PathBuf;

#[derive(smart_default::SmartDefault)]
pub struct Work {
    delta_open: bool,
    delta_base: Base,
    delta_scroll: usize,
    visit: Option<Visit>,
    /// The job of the agent in the background: one at a time.
    job: Option<RecapJob>,
    /// The recaps that wait, and when an automatic one can start.
    recaps: Recaps,
    reviews: Reviews,
    /// The files that wait for a title or front matter.
    meta: Metadata,
    /// The file of the delta pane in git HEAD: its path, and its text there; none: a new file.
    head: Latest<Option<(String, Option<String>)>>,
    /// The path whose text in git HEAD the model asked for last.
    head_asked: Option<String>,
}

impl Work {
    pub fn delta_open(&self) -> bool {
        self.delta_open
    }

    /// Open or close the delta, at its top. True when it is open.
    pub fn toggle_delta(&mut self) -> bool {
        self.delta_open = !self.delta_open;
        self.delta_scroll = 0;
        self.delta_open
    }

    pub fn close_delta(&mut self) {
        self.delta_open = false;
    }

    /// What the delta compares the note with.
    /// The text of `rel` in git HEAD, when the runtime told it: none inside for a new file.
    pub fn head_of(&self, rel: &str) -> Option<&Option<String>> {
        self.head.value().as_ref().filter(|(of, _)| of == rel).map(|(_, text)| text)
    }

    /// A ticket to ask for the text of `rel` in git HEAD, when the model did not ask for it yet.
    pub fn ask_head(&mut self, rel: &str) -> Option<Ticket> {
        if self.head_asked.as_deref() == Some(rel) {
            return None;
        }
        self.head_asked = Some(rel.to_string());
        Some(self.head.start().0)
    }

    /// The next step of the model asks for the head again: the file or git can be different.
    pub fn head_again(&mut self) {
        self.head_asked = None;
    }

    pub(crate) fn head_read(&mut self, ticket: Ticket, rel: String, text: Option<String>) {
        self.head.resolve(ticket, Some((rel, text)));
    }

    pub fn base(&self) -> Base {
        self.delta_base
    }

    /// The other base, from the top of the delta.
    pub fn switch_base(&mut self) {
        self.delta_base = if self.delta_base == Base::LastVisit { Base::GitHead } else { Base::LastVisit };
        self.delta_scroll = 0;
    }

    pub fn delta_scroll(&self) -> usize {
        self.delta_scroll
    }

    pub fn delta_top(&mut self) {
        self.delta_scroll = 0;
    }

    /// The end of the delta: the draw fits it to the text.
    pub fn delta_bottom(&mut self) {
        self.delta_scroll = usize::MAX / 2;
    }

    pub fn scroll_delta(&mut self, up: bool, n: usize) {
        self.delta_scroll = if up { self.delta_scroll.saturating_sub(n) } else { self.delta_scroll + n };
    }

    /// The draw of the delta: the scroll stays in the text; `max` is its last first row.
    pub fn fit_delta(&mut self, max: usize) -> usize {
        self.delta_scroll = self.delta_scroll.min(max);
        self.delta_scroll
    }

    pub fn visit(&self) -> Option<&Visit> {
        self.visit.as_ref()
    }

    /// Scrolls and clicks on the note on screen.
    pub fn interact(&mut self, n: u32) {
        if let Some(v) = self.visit.as_mut() {
            v.interactions += n;
        }
    }

    pub fn mark_edited(&mut self) {
        if let Some(v) = self.visit.as_mut() {
            v.edited = true;
        }
    }

    /// The visit counts as work: an edit, or enough scrolls and clicks.
    pub fn visit_counts(&self) -> bool {
        self.visit.as_ref().is_some_and(|v| v.edited || v.interactions >= ENGAGED)
    }

    /// The visit that ends, for the app to keep when it counted.
    /// The document of the visit has a new path: the visit goes on under it.
    pub fn visit_moved(&mut self, old: &std::path::Path, new: &std::path::Path) {
        if let Some(visit) = self.visit.as_mut().filter(|visit| visit.path == old) {
            visit.path = new.to_path_buf();
        }
    }

    pub fn take_visit(&mut self) -> Option<Visit> {
        self.visit.take()
    }

    /// A new visit of the document on the screen, or none.
    pub fn start_visit(&mut self, path: Option<PathBuf>) {
        self.visit = path.map(|path| Visit { path, interactions: 0, edited: false });
    }

    pub fn job(&self) -> Option<&RecapJob> {
        self.job.as_ref()
    }

    pub fn job_mut(&mut self) -> Option<&mut RecapJob> {
        self.job.as_mut()
    }

    /// The agent has no job in the background.
    pub fn free(&self) -> bool {
        self.job.is_none() && !self.recaps.reads()
    }

    pub fn start(&mut self, job: RecapJob) {
        self.job = Some(job);
    }

    pub fn take_job(&mut self) -> Option<RecapJob> {
        self.job.take()
    }

    /// A message of the recaps (COMP-5).
    pub fn recaps_msg(&mut self, msg: crate::core::recaps::Msg) -> Vec<crate::core::recaps::Out> {
        self.recaps.update(msg)
    }

    /// The recaps: the ones that wait, and when an automatic one can start.
    pub fn recaps(&self) -> &Recaps {
        &self.recaps
    }

    /// A message of the reviews (COMP-5).
    pub fn review_msg(&mut self, msg: crate::core::reviews::Msg) -> Vec<crate::core::reviews::Out> {
        self.reviews.update(msg)
    }

    /// A message of the metadata (COMP-5).
    pub fn meta_msg(&mut self, msg: crate::core::meta::Msg) -> Vec<crate::core::meta::Out> {
        self.meta.update(msg)
    }

    /// The reviews: the ones that wait, and the one on the screen.
    pub fn reviews(&self) -> &Reviews {
        &self.reviews
    }
}

#[cfg(test)]
#[path = "work_tests.rs"]
mod tests;
