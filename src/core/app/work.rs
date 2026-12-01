//! The work on a document: the delta and its base, the visit that counts, and the jobs that the
//! agent does in the background: recaps and reviews (ADR 0008). The work does not see the app.
use super::{AUTO_PER_HOUR, AUTO_REST, Base, ENGAGED, IDLE, Latest, RecapJob, Ticket, Visit};
use crate::agent::work::{Review, Reviews};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::time::{Duration, Instant};

#[derive(smart_default::SmartDefault)]
pub struct Work {
    delta_open: bool,
    delta_base: Base,
    delta_scroll: usize,
    visit: Option<Visit>,
    /// The job of the agent in the background: one at a time.
    job: Option<RecapJob>,
    /// The files whose recap the user asked for.
    queue: VecDeque<String>,
    /// The runtime reads the input of a recap: of this file, which the user asked for, or of
    /// the file that needs an automatic one.
    input: Option<Option<String>>,
    /// The time of the last answer that no file needs an automatic recap.
    rested: Option<Instant>,
    reviews: Reviews,
    /// The times of the automatic recaps of the last hour.
    auto: Vec<Instant>,
    /// The file of the delta pane in git HEAD: its path, and its text there; none: a new file.
    head: Latest<Option<(String, Option<String>)>>,
    /// The path whose text in git HEAD the model asked for last.
    head_asked: Option<String>,
    /// The time of the last key or click: recaps wait until the user is idle.
    last_input: Option<Instant>,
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
        self.job.is_none() && self.input.is_none()
    }

    /// The model asks for the input of a recap: of `asked`, or of an automatic one.
    pub fn read_input(&mut self, asked: Option<String>) {
        self.input = Some(asked);
    }

    /// The input came. The file that the user asked for, when the answer has none to give.
    pub fn input_read(&mut self) -> Option<String> {
        self.input.take().flatten()
    }

    /// The recap of `rel` goes first: its input came while the agent had no time for it.
    pub fn recap_first(&mut self, rel: String) {
        self.queue.push_front(rel);
    }

    /// No file needs an automatic recap now: the model asks again after `AUTO_REST`.
    pub fn rest(&mut self, now: Instant) {
        self.rested = Some(now);
    }

    pub fn start(&mut self, job: RecapJob) {
        self.job = Some(job);
    }

    pub fn take_job(&mut self) -> Option<RecapJob> {
        self.job.take()
    }

    /// A recap of the file is in work, or waits.
    pub fn recap_waits(&self, rel: &str) -> bool {
        let read = self.input.as_ref().is_some_and(|asked| asked.as_deref() == Some(rel));
        read || self.job.as_ref().is_some_and(|j| j.rel == rel) || self.queue.iter().any(|r| r == rel)
    }

    /// The user asked for a recap of the file.
    pub fn ask_recap(&mut self, rel: String) {
        self.queue.push_back(rel);
    }

    pub fn next_recap(&mut self) -> Option<String> {
        self.queue.pop_front()
    }

    /// A key or a click came now.
    pub fn input_now(&mut self, now: Instant) {
        self.last_input = Some(now);
    }

    /// The last key or click came at `at`.
    pub fn input_at(&mut self, at: Instant) {
        self.last_input = Some(at);
    }

    /// An automatic recap can start: the user is idle long enough, and the hour has room.
    pub fn auto_allowed(&mut self, now: Instant) -> bool {
        self.auto.retain(|t| now.saturating_duration_since(*t) < Duration::from_secs(3600));
        let rests = self.rested.is_some_and(|t| now.saturating_duration_since(t) < AUTO_REST);
        let idle = self.last_input.is_none_or(|at| now.saturating_duration_since(at) >= IDLE);
        !rests && idle && self.auto.len() < AUTO_PER_HOUR
    }

    /// The time at which an automatic recap can start: the user is idle long enough, the rest
    /// after "no file" is over, and the hour has room.
    pub fn auto_at(&self, now: Instant) -> Instant {
        let idle = self.last_input.map_or(now, |at| at + IDLE);
        let rest = self.rested.map_or(now, |at| at + AUTO_REST);
        let full = self.auto.len() >= AUTO_PER_HOUR;
        let room = self.auto.iter().min().filter(|_| full).map_or(now, |first| *first + Duration::from_secs(3600));
        idle.max(rest).max(room)
    }

    /// Something changed that can give a file a new text: the rest after "no file" ends.
    pub fn stir(&mut self) {
        self.rested = None;
    }

    /// An automatic recap starts now.
    pub fn count_auto(&mut self, now: Instant) {
        self.auto.push(now);
    }

    /// The review key: the first press waits for the second. True at a second press within `chord`.
    pub fn review_chord(&mut self, chord: Duration, now: Instant) -> bool {
        if self.reviews.armed.take().is_some_and(|t| now.saturating_duration_since(t) < chord) {
            return true;
        }
        self.reviews.armed = Some(now);
        false
    }

    /// The user asked for a review of the file. False when one waits already.
    pub fn ask_review(&mut self, rel: String) -> bool {
        let new = !self.reviews.queue.contains(&rel);
        if new {
            self.reviews.queue.push_back(rel);
        }
        new
    }

    pub fn next_review(&mut self) -> Option<String> {
        self.reviews.queue.pop_front()
    }

    /// A review of the file waits for the agent.
    pub fn review_waits(&self, rel: &str) -> bool {
        self.reviews.queue.iter().any(|r| r == rel)
    }

    pub fn show_review(&mut self, review: Review) {
        self.reviews.shown = Some(review);
    }

    /// The review on the screen.
    pub fn review(&self) -> Option<&Review> {
        self.reviews.shown.as_ref()
    }

    /// The review goes when `here`, the open file, is not its file.
    pub fn keep_review_of(&mut self, here: Option<&str>) {
        if self.reviews.shown.as_ref().is_some_and(|r| Some(r.rel.as_str()) != here) {
            self.reviews.shown = None;
        }
    }
}

#[cfg(test)]
#[path = "work_tests.rs"]
mod tests;
