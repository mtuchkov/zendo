//! The work on a document, a component of the docs group (COMP-1; docs/zendo/work.md, ADR 0008):
//! the delta pane and its base, the diff of the pane and the text of its changes, and the visit
//! that counts as work. The parent reads the file, keeps the visits in the state, and moves the
//! focus (COMP-7). The jobs of the agent are `jobs`.
use crate::core::shared::tree::base::{AtBase, BaseSaid};
use crate::core::shared::{Latest, Ticket};
use crate::text::{ink, markdown};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

mod label;
mod msg;
mod view;
pub use crate::core::shared::delta_base::Base;
pub use crate::core::shared::work_io::{Diffed, ENGAGED};

/// The commit of a text of a base, and the choice of the base of the worktree that it came with
/// (WORK-16).
type Of = (Base, u64);
pub use crate::core::shared::delta_base::DeltaView as View;
pub use msg::{Msg, Out};

/// One stay on a note. It counts as work after an edit or enough scrolls and clicks.
#[derive(Clone, Debug)]
struct Visit {
    path: PathBuf,
    interactions: u32,
    edited: bool,
}

impl Visit {
    /// The visit that ended and counted, for the parent to keep.
    fn ended(self) -> Out {
        Out::Ended {
            path: self.path,
            interactions: self.interactions,
            edited: self.edited,
        }
    }

    /// The visit counts as work: an edit, or enough scrolls and clicks.
    fn counts(&self) -> bool {
        self.edited || self.interactions >= ENGAGED
    }
}

#[derive(smart_default::SmartDefault)]
pub struct Work {
    delta_open: bool,
    delta_base: Base,
    delta_scroll: usize,
    visit: Option<Visit>,
    /// The file of the delta pane in a commit, git HEAD or `main`: the commit, its path, and its
    /// text there; none: a new file.
    head: Latest<Option<(Of, String, AtBase)>>,
    /// The commit and the path whose text the model asked for last.
    head_asked: Option<(Of, String)>,
    /// The commit of the last ask, whose ticket is the one that waits.
    head_commit: Of,
    /// The choices of the base of a worktree so far (WORK-16).
    base_moves: u64,
    /// The texts of git HEAD that came: the identity of the last one in the key of the diff.
    head_reads: u64,
    /// The key of the input of the diff that the runtime makes now: one at a time (ASYNC-4).
    diff_asked: Option<u64>,
    /// The last diffs that came into the cache of the view and that it keeps, the newest last: the
    /// pane shows the newest of its document until the next one comes (VIEW-7).
    diffs: Vec<Diffed>,
    /// The key of the input whose diff failed: it is not asked for again (FAIL-1).
    diff_failed: Option<u64>,
    /// The rows of the recaps of notes with no theme, under the key of their text and width, the
    /// newest last: the head of a note takes them, and the view renders none (VIEW-4, S81-121).
    recaps: Vec<(u64, Vec<ink::Row>)>,
    /// The recaps that the model laid so far: a test sees that a key lays none (BUDGET-1).
    recaps_laid: usize,
}

/// The recaps whose rows the model keeps: the note that shows, at its widths, and the preview.
const RECAPS: usize = 8;

/// The key of the rows of the recap `text` at `width`.
fn recap_key(text: &str, width: usize) -> u64 {
    let mut h = DefaultHasher::new();
    Hash::hash(&(text, width), &mut h);
    Hasher::finish(&h)
}

/// The diffs that the model names: the last one of the document that shows, and of the one before.
const DIFFS: usize = 2;

impl Work {
    /// The rows of the recap `text` at `width`, when the model laid them.
    pub fn recap_rows(&self, text: &str, width: usize) -> Option<&[ink::Row]> {
        let key = recap_key(text, width);
        self.recaps
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, rows)| rows.as_slice())
    }

    /// Lay the rows of the recap `text` at `width`, with the two columns of its bar taken, when the
    /// model has none (S81-121).
    fn lay_recap(&mut self, text: &str, width: usize) {
        if self.recap_rows(text, width).is_some() {
            return;
        }
        // No highlight in `update`: the code of a recap shows plain (ASYNC-4).
        let rows = markdown::inked_light(&markdown::plain(text), width.saturating_sub(2)).lines;
        self.recaps.push((recap_key(text, width), rows));
        self.recaps_laid += 1;
    }

    /// Lay the rows of each recap of `batch` that the model has none of, and then push out the
    /// oldest rows past `RECAPS`, but none of the batch: the heads show each of them now (S81-121).
    fn lay_recaps(&mut self, batch: &[(String, usize)]) {
        batch
            .iter()
            .for_each(|(text, width)| self.lay_recap(text, *width));
        let shown: Vec<u64> = batch
            .iter()
            .map(|(text, width)| recap_key(text, *width))
            .collect();
        let mut over = self.recaps.len().saturating_sub(RECAPS);
        self.recaps.retain(|(key, _)| {
            let goes = over > 0 && !shown.contains(key);
            over -= usize::from(goes);
            !goes
        });
    }

    /// The recaps that the model laid so far.
    pub fn recaps_laid(&self) -> usize {
        self.recaps_laid
    }

    /// Open or close the delta, at its top. True when it is open.
    fn toggle_delta(&mut self) -> bool {
        self.delta_open = !self.delta_open;
        self.delta_scroll = 0;
        self.delta_open
    }

    fn close_delta(&mut self) {
        self.delta_open = false;
    }

    /// The text of `rel` at the base, when the runtime told it: none inside for a new file.
    fn head_of(&self, rel: &str) -> Option<&Option<String>> {
        self.head_read_of(rel).map(|read| &read.text)
    }

    /// What the runtime told about the base of `rel` with its text: its name, or why it is missing
    /// (WORK-15, WORK-17).
    fn head_said(&self, rel: &str) -> Option<&BaseSaid> {
        self.head_read_of(rel).map(|read| &read.said)
    }

    fn head_read_of(&self, rel: &str) -> Option<&AtBase> {
        let commit = self.of();
        self.head
            .value()
            .as_ref()
            .filter(|(c, of, _)| *c == commit && of == rel)
            .map(|(_, _, read)| read)
    }

    /// The commit of the base now; for the base of the worktree, with the choice that it counts
    /// from (WORK-16).
    fn of(&self) -> Of {
        let commit = view::commit_of(self.delta_base);
        (
            commit,
            if commit == Base::Worktree {
                self.base_moves
            } else {
                0
            },
        )
    }

    /// The user chose another base of a worktree: the delta reads it again (WORK-16).
    fn base_moved(&mut self) {
        self.base_moves += 1;
    }

    /// A ticket to ask for the text of `rel` in the commit of the base, git HEAD or `main`, when
    /// the model did not ask for it yet.
    /// The ask that it replaces, whose ticket comes too, is cancelled (TICKET-6).
    fn ask_head(&mut self, rel: &str) -> Option<(Ticket, Option<Ticket>)> {
        let asked = (self.of(), rel.to_string());
        if self.head_asked.as_ref() == Some(&asked) {
            return None;
        }
        self.head_commit = asked.0;
        self.head_asked = Some(asked);
        Some(self.head.start())
    }

    /// The pane closed: the read of the text in git HEAD that waits ends, and the pane asks
    /// again when it opens; the ticket of the read, which is cancelled (TICKET-7).
    fn end_head(&mut self) -> Option<Ticket> {
        let ended = self.head.cancel();
        if ended.is_some() {
            self.head_asked = None;
        }
        ended
    }

    /// The next step of the model asks for the head again: the file or git can be different.
    fn head_again(&mut self) {
        self.head_asked = None;
    }

    /// The text of the base for `ticket`, while the model waits for it (TICKET-1); a checkout
    /// whose default base `main` is missing while `origin/main` is there needs `main`, unless the
    /// base moved since the read was asked (FILES-147).
    fn head_read(&mut self, ticket: Ticket, rel: String, read: AtBase) -> Option<Out> {
        let asked_now = self.head_commit == self.of();
        let need = read.said.main_from_origin.clone().filter(|_| asked_now);
        if !self
            .head
            .resolve(ticket, Some((self.head_commit, rel, read)))
        {
            return None;
        }
        self.head_reads += 1;
        need.map(Out::NeedMain)
    }

    /// Whether the diff of the input with the key `key` needs no ask: an ask runs, or the diff
    /// of that input failed.
    fn diff_waits(&self, key: u64) -> bool {
        self.diff_asked.is_some() || self.diff_failed == Some(key)
    }

    /// The last diff of the document `path` that came.
    fn diffed(&self, path: &Path) -> Option<&Diffed> {
        self.diffs.iter().rev().find(|d| d.path == path)
    }

    /// The key of the input and the rows of the last diff of the document `path` that came, which
    /// the pane shows; no rows: no change (VIEW-7).
    pub fn diff_of(&self, path: &Path) -> Option<(u64, Option<usize>)> {
        self.diffed(path).map(|d| (d.key, d.rows))
    }

    /// Whether the diff of the document `path` with the input `key` needs an ask.
    fn diff_wanted(&self, path: &Path, key: u64) -> bool {
        !self.diff_waits(key) && self.diffed(path).is_none_or(|d| d.key != key)
    }

    /// The diff with the key `key` was asked for, and is the last one asked.
    fn diff_ask(&mut self, key: u64) {
        self.diff_asked = Some(key);
    }

    /// A diff came, and the cache keeps the diffs with the keys `kept`: the pane shows it, and the
    /// next one can be asked for.
    fn diff_came(&mut self, diffed: Diffed, kept: &[u64]) {
        (self.diff_asked, self.diff_failed) = (None, None);
        self.diffs
            .retain(|d| d.key != diffed.key && kept.contains(&d.key));
        self.diffs.push(diffed);
        let over = self.diffs.len().saturating_sub(DIFFS);
        self.diffs.drain(..over);
    }

    /// The diff of the input with the key `key` failed: the pane keeps what it shows.
    fn diff_failed(&mut self, key: u64) {
        (self.diff_asked, self.diff_failed) = (None, Some(key));
    }

    /// The choices of the base of a worktree so far (WORK-16).
    #[cfg(test)]
    pub fn base_moves(&self) -> u64 {
        self.base_moves
    }

    fn base(&self) -> Base {
        self.delta_base
    }

    /// The other base, from the top of the delta.
    fn switch_base(&mut self) {
        self.delta_base = view::next_base(self.delta_base);
        self.delta_scroll = 0;
    }

    fn delta_top(&mut self) {
        self.delta_scroll = 0;
    }

    /// The end of the delta: the draw fits it to the text.
    fn delta_bottom(&mut self) {
        self.delta_scroll = usize::MAX / 2;
    }

    fn scroll_delta(&mut self, up: bool, n: usize) {
        self.delta_scroll = if up {
            self.delta_scroll.saturating_sub(n)
        } else {
            self.delta_scroll + n
        };
    }

    /// The draw of the delta: the scroll stays in the text; `max` is its last first row.
    fn fit_delta(&mut self, max: usize) -> usize {
        self.delta_scroll = self.delta_scroll.min(max);
        self.delta_scroll
    }

    /// The visit follows the note on screen: the same note keeps its visit; another one ends it, and
    /// a new one starts. What counted of the visit that ended, for the parent to keep.
    fn follow(&mut self, here: Option<PathBuf>) -> Option<Visit> {
        if self.visit_path() == here.as_deref() {
            return None;
        }
        let ended = self.take_visit();
        self.start_visit(here);
        ended
    }

    /// The document of the visit that runs.
    pub fn visit_path(&self) -> Option<&Path> {
        self.visit.as_ref().map(|v| v.path.as_path())
    }

    /// The document of the visit that runs and counts as work.
    fn counted_visit(&self) -> Option<&Path> {
        self.visit
            .as_ref()
            .filter(|v| v.counts())
            .map(|v| v.path.as_path())
    }

    /// Scrolls and clicks on the note on screen.
    fn interact(&mut self, n: u32) {
        if let Some(v) = self.visit.as_mut() {
            v.interactions += n;
        }
    }

    fn mark_edited(&mut self) {
        if let Some(v) = self.visit.as_mut() {
            v.edited = true;
        }
    }

    /// The visit counts as work: an edit, or enough scrolls and clicks.
    fn visit_counts(&self) -> bool {
        self.visit.as_ref().is_some_and(Visit::counts)
    }

    /// The visit that ends, for the app to keep when it counted.
    /// The document of the visit has a new path: the visit goes on under it.
    fn visit_moved(&mut self, old: &Path, new: &Path) {
        if let Some(visit) = self.visit.as_mut().filter(|visit| visit.path == old) {
            visit.path = new.to_path_buf();
        }
    }

    /// The visit ends: the visit that counted as work, for the parent to keep.
    fn take_visit(&mut self) -> Option<Visit> {
        self.visit.take().filter(Visit::counts)
    }

    /// A new visit of the document on the screen, or none.
    fn start_visit(&mut self, path: Option<PathBuf>) {
        self.visit = path.map(|path| Visit {
            path,
            interactions: 0,
            edited: false,
        });
    }
}

#[cfg(test)]
#[path = "work_tests.rs"]
mod tests;
