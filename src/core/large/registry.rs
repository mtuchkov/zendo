//! The owners of the large documents that are open, by their numbers: the registry gives each
//! document that opens a new number, never one that it gave before, so that a late answer for a
//! closed document finds no owner, and the abort handles of two documents never share a key
//! (A6W-25). It routes each answer of the runtime to the owner of its document (A6W-26). It keeps
//! the read view of the large document that the note pane shows (A6b stage 3a, `view`): a key
//! moves the view over the line index and asks the owner for its lines, and never waits for the
//! disk.
use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;
use std::path::PathBuf;

use super::view::View;
use super::{Move, Step};
use super::steps::{dropped, saved_words, settled};
use super::{Large, News, Out, Saved, Writing};
use crate::core::shared::large_draw::Draw;
use crate::text::windows::Shape;

/// A message of the large documents (COMP-5): an answer of the runtime, or what a view asks.
#[derive(Debug)]
pub enum Msg {
    News(News),
    Open { path: PathBuf, shape: Shape },
    Show { doc: u64, view: Range<usize> },
    Ahead { doc: u64, lines: Range<usize> },
    /// The watch of the disk tells that the file of the document that the view shows changed
    /// (A6W-31).
    Touched,
    /// The file at `path` opens again: when the view shows it, its document is scanned again, and
    /// the place of the open waits for that scan (A6W-120).
    Reopen(PathBuf),
    /// The exit asks: the edits of the document of the view go to the save, or, when they are in
    /// no file, the out `Stays` says that zendo stays open once (WRITE-7, WRITE-34).
    Quit,
    Close(u64),
    /// The note pane shows the large document at `path`, `height` lines high: its owner opens
    /// with the view at the top, unless the view shows that document already.
    View { path: PathBuf, shape: Shape, height: usize },
    /// The view moves; the screen has `height` lines.
    Move { by: Move, height: usize },
    /// The screen has `height` lines: the view keeps its cursor in it and in the document.
    Fit { height: usize },
    /// The note pane shows another document: the owner of the view closes; edits that are not
    /// saved are saved first.
    Hide,
    /// A step of write mode on the document of the view; the screen has `height` lines.
    Write { step: Step, height: usize },
}

#[derive(Debug, Default)]
pub struct LargeDocs {
    /// The number of the next document.
    next: u64,
    pub(super) owners: BTreeMap<u64, Large>,
    /// The read view of the large document that the note pane shows.
    pub(super) view: Option<View>,
    /// The documents that the note pane left while their save ran: each stays, with its draft,
    /// until its saves and the scans after them end (A6W-131); the exit waits for them (WRITE-7).
    pub(super) leaving: BTreeSet<u64>,
    pub(super) drops: u64,
}

impl LargeDocs {
    /// Opens the document at `path`: its number, and the command of its scan.
    pub(super) fn open(&mut self, path: PathBuf, shape: Shape) -> (u64, Vec<Out>) {
        let doc = self.next;
        self.next += 1;
        let (owner, cmds) = Large::open(doc, path, shape);
        self.owners.insert(doc, owner);
        (doc, cmds)
    }

    /// The owner of the document `doc`: the unit tests read it.
    #[cfg(test)]
    pub(crate) fn get(&self, doc: u64) -> Option<&Large> {
        self.owners.get(&doc)
    }

    /// The view of the document `doc` shows `view`.
    pub(super) fn show(&mut self, doc: u64, view: Range<usize>) -> Vec<Out> {
        self.owners.get_mut(&doc).map(|owner| owner.show(view)).unwrap_or_default()
    }

    /// The view of the document `doc` will show `lines` soon: read them ahead.
    pub(super) fn ahead(&mut self, doc: u64, lines: Range<usize>) -> Vec<Out> {
        self.owners.get_mut(&doc).map(|owner| owner.ahead(lines)).unwrap_or_default()
    }

    /// The document `doc` closes: its owner goes, and the requests that wait are cancelled.
    pub(super) fn close(&mut self, doc: u64) -> Vec<Out> {
        self.owners.remove(&doc).map(|mut owner| owner.close()).unwrap_or_default()
    }

    /// The file of the document `doc` changed on disk: it is scanned again (A6W-31).
    pub(super) fn touched(&mut self, doc: u64) -> Vec<Out> {
        self.owners.get_mut(&doc).map(Large::touched).unwrap_or_default()
    }

    /// The document `doc` opens again: the place of an older open that waits for a line goes.
    fn reopen(&mut self, doc: u64) -> Vec<Out> {
        self.view.iter_mut().filter(|view| view.doc() == doc).for_each(View::forget);
        self.owners.get_mut(&doc).map(Large::reopen).unwrap_or_default()
    }

    /// Does `msg`: an answer goes to the owner of its document (`answer`); an open gives its
    /// number in the command of its scan.
    pub fn update(&mut self, msg: Msg) -> Vec<Out> {
        match msg {
            Msg::Write { step, height } => self.write(step, height),
            Msg::Hide => self.hide(),
            Msg::View { path, shape, height } => self.view(path, shape, height),
            Msg::News(news) => self.answer(news),
            Msg::Open { path, shape } => self.open(path, shape).1,
            Msg::Show { doc, view } => self.show(doc, view),
            Msg::Ahead { doc, lines } => self.ahead(doc, lines),
            Msg::Touched => self.view.as_ref().map(View::doc).map(|doc| self.touched(doc)).unwrap_or_default(),
            Msg::Reopen(path) => self.view.as_ref().filter(|view| view.path() == path).map(View::doc).map(|doc| self.reopen(doc)).unwrap_or_default(),
            Msg::Quit => self.quit(),
            Msg::Close(doc) => self.close(doc),
            Msg::Move { by, height } => self.moved(Some(by), height),
            Msg::Fit { height } => self.fit(height),
        }
    }

    /// The read view of the large document that the note pane shows: the unit tests read it.
    #[cfg(test)]
    pub(crate) fn shown(&self) -> Option<&View> {
        self.view.as_ref()
    }

    /// What the screen draws of the view in `height` lines, as plain data (VIEW-1): the rows from
    /// its top, the line of its cursor, the words of the last failure of its owner, and the caret
    /// of write mode; no rows while no view shows. A view always has its owner: `view` opens them
    /// together and `hide` closes them together, and only the unit tests send `Msg::Close` for the
    /// document of the view.
    pub fn draw(&self, height: usize) -> Draw {
        let Some((view, owner)) = self.view.as_ref().and_then(|view| Some((view, self.owners.get(&view.doc())?))) else { return Draw::default() };
        let rows = owner.rows(view.top()..view.top() + height);
        let caret = owner.writing().filter(|writing| writing.on()).map(Writing::col);
        Draw { cursor: view.row().checked_sub(view.top()).filter(|at| *at < rows.len()), rows, failed: owner.failed().unwrap_or_default().to_string(), caret }
    }

    /// The rows of the `height` lines of the view from its top, with the words of the last
    /// failure of its owner: the unit tests read them.
    #[cfg(test)]
    pub(crate) fn rows(&self, height: usize) -> Option<(Vec<super::Row>, Option<&str>)> {
        let view = self.view.as_ref()?;
        let owner = self.owners.get(&view.doc())?;
        Some((owner.rows(view.top()..view.top() + height), owner.failed()))
    }

    /// The view of the document at `path`: a new owner, unless the view shows it already; the
    /// owner of another view goes as the note pane leaves it, its edits saved first (A6W-130).
    fn view(&mut self, path: PathBuf, shape: Shape, height: usize) -> Vec<Out> {
        if self.view.as_ref().is_some_and(|view| view.path() == path) {
            return self.moved(None, height);
        }
        let mut outs = self.hide();
        let (doc, mut cmds) = self.open(path.clone(), shape);
        let view = View::new(doc, path, height);
        cmds.extend(self.show(doc, view.lines()));
        self.view = Some(view);
        outs.extend(cmds);
        outs
    }

    /// The view after the move `by`, or after a new height of the screen: the owner reads what no
    /// window holds of the new view. A view that stays asks for nothing; before the first scan
    /// ends, the view does not move.
    fn moved(&mut self, by: Option<Move>, height: usize) -> Vec<Out> {
        let Some(view) = self.view.as_mut() else { return Vec::new() };
        let Some(lines) = self.owners.get(&view.doc()).and_then(Large::lines) else { return Vec::new() };
        let before = view.clone();
        view.moved(by, height, lines);
        if by.is_none() && *view == before {
            return Vec::new();
        }
        let (doc, shown) = (view.doc(), view.lines());
        self.show(doc, shown)
    }

    /// The screen has `height` lines: the view keeps its cursor in it and in the document. A line
    /// past the end that a later scan counted took the view there: the words that the file has no
    /// such line go (A6W-120).
    fn fit(&mut self, height: usize) -> Vec<Out> {
        let missed = self.view.as_ref().and_then(View::missed);
        let mut outs = self.moved(None, height);
        let reached = missed.filter(|_| self.view.as_ref().is_some_and(|view| view.missed().is_none()));
        outs.extend(reached.map(Out::Reached));
        outs
    }

    /// An answer of the runtime goes to the owner of its document; an answer for a document that
    /// closed is dropped. The answer of a save gets the lines of the view (`Large::saved`). A
    /// document that the note pane left closes once no save of it runs; edits that its saves
    /// could not write go, and the status line says so (A6W-131).
    fn answer(&mut self, msg: News) -> Vec<Out> {
        let said = saved_words(&msg);
        let (was, drops) = (self.shown_owner().and_then(Large::in_no_file).is_some(), self.drops);
        let mut outs = self.answered(msg);
        // An answer that leaves the edits in no file says so: a scan that makes them a conflict, a
        // scan after a save that fails (A6W-102, A6W-132, A6W-190).
        let lost = (!was).then(|| self.shown_owner().and_then(Large::in_no_file)).flatten().map(|why| format!("{}: the edits are in no file: {why}", self.shown_name()));
        let words = said.or(lost);
        let stays = words.is_some() || self.drops > drops;
        outs.extend(words.map(Out::Flash));
        outs.extend(stays.then_some(Out::Stays));
        outs
    }

    /// The outs of the answer `msg`, with the backup that a save met.
    fn answered(&mut self, msg: News) -> Vec<Out> {
        // A backup that a save met waits for the choice also when the document closed while the
        // save ran: the answer of a cancelled save may still come (COMP-3, WRITE-26).
        let backup = match &msg {
            News::Saved { answer: Ok(Saved::Waits(waiting)), .. } => Some(Out::Backup(waiting.clone())),
            _ => None,
        };
        backup.into_iter().chain(self.answer_of(msg)).collect()
    }

    /// The outs of the owner that takes the answer `msg`, none when its document closed.
    fn answer_of(&mut self, msg: News) -> Vec<Out> {
        let doc = msg.doc();
        let shown = self.view.as_ref().filter(|view| view.doc() == doc).map_or(0..0, View::lines);
        let Some(owner) = self.owners.get_mut(&doc) else { return Vec::new() };
        let mut outs = match msg {
            News::Saved { ticket, answer, .. } => owner.saved(ticket, &answer, shown),
            msg => owner.update(msg),
        };
        if !self.leaving.contains(&doc) || !settled(owner) {
            return outs;
        }
        if owner.writing().is_some_and(Writing::lost_on_close) {
            outs.push(dropped(&mut self.drops, owner));
        }
        self.leaving.remove(&doc);
        outs.extend(self.close(doc));
        outs
    }

    /// The write mode of the document of the view, while it has one.
    #[cfg(not(test))]
    pub(super) fn writing(&self) -> Option<&Writing> {
        self.shown_owner()?.writing()
    }

    /// The write mode of the document of the view, while it has one: the unit tests of the root
    /// and of the runtime read its draft too.
    #[cfg(test)]
    pub(crate) fn writing(&self) -> Option<&Writing> {
        self.shown_owner()?.writing()
    }

    /// Write mode is on in the document of the view.
    pub fn writes(&self) -> bool {
        self.writing().is_some_and(Writing::on)
    }

    /// A save of a large document runs, or waits for a scan that runs: the exit waits for it
    /// (WRITE-7). A draft whose scan after its save failed waits for nothing (A6W-180).
    pub fn saving(&self) -> bool {
        self.owners.values().any(|owner| !settled(owner))
    }

    /// The owner of the document of the view.
    pub(super) fn shown_owner(&self) -> Option<&Large> {
        self.owners.get(&self.view.as_ref()?.doc())
    }

    /// The times that edits of a document that closed were dropped, each with its words.
    pub fn drops(&self) -> u64 {
        self.drops
    }
}

#[cfg(test)]
#[path = "registry_tests.rs"]
mod tests;
