//! The owners of the large documents that are open, by their numbers: the registry gives each
//! document that opens a new number, never one that it gave before, so that a late answer for a
//! closed document finds no owner, and the abort handles of two documents never share a key
//! (A6W-25). It routes each answer of the runtime to the owner of its document (A6W-26). It keeps
//! the read view of the large document that the note pane shows (A6b stage 3a, `view`): a key
//! moves the view over the line index and asks the owner for its lines, and never waits for the
//! disk.
use std::collections::BTreeMap;
use std::ops::Range;
use std::path::PathBuf;

use super::view::{Move, View};
use super::{Large, LargeMsg, Row};
use crate::core::app::Cmd;
use crate::text::windows::Shape;

/// What the docs group gives the large documents: an answer of the runtime, or what a view asks.
#[derive(Debug)]
pub enum LargeEvent {
    Answer(LargeMsg),
    Open { path: PathBuf, shape: Shape },
    Show { doc: u64, view: Range<usize> },
    Ahead { doc: u64, lines: Range<usize> },
    /// The watch of the disk tells that the file of `doc` changed.
    Touched(u64),
    Close(u64),
    /// The note pane shows the large document at `path`, `height` lines high: its owner opens
    /// with the view at the top, unless the view shows that document already.
    View { path: PathBuf, shape: Shape, height: usize },
    /// The view moves; the screen has `height` lines.
    Move { by: Move, height: usize },
    /// The screen has `height` lines: the view keeps its cursor in it and in the document.
    Fit { height: usize },
    /// The note pane shows another document: the owner of the view closes.
    Hide,
}

#[derive(Debug, Default)]
pub struct LargeDocs {
    /// The number of the next document.
    next: u64,
    owners: BTreeMap<u64, Large>,
    /// The read view of the large document that the note pane shows.
    view: Option<View>,
}

impl LargeDocs {
    /// Opens the document at `path`: its number, and the command of its scan.
    pub fn open(&mut self, path: PathBuf, shape: Shape) -> (u64, Vec<Cmd>) {
        let doc = self.next;
        self.next += 1;
        let (owner, cmds) = Large::open(doc, path, shape);
        self.owners.insert(doc, owner);
        (doc, cmds)
    }

    pub fn get(&self, doc: u64) -> Option<&Large> {
        self.owners.get(&doc)
    }

    /// The view of the document `doc` shows `view`.
    pub fn show(&mut self, doc: u64, view: Range<usize>) -> Vec<Cmd> {
        self.owners.get_mut(&doc).map(|owner| owner.show(view)).unwrap_or_default()
    }

    /// The view of the document `doc` will show `lines` soon: read them ahead.
    pub fn ahead(&mut self, doc: u64, lines: Range<usize>) -> Vec<Cmd> {
        self.owners.get_mut(&doc).map(|owner| owner.ahead(lines)).unwrap_or_default()
    }

    /// The document `doc` closes: its owner goes, and the requests that wait are cancelled.
    pub fn close(&mut self, doc: u64) -> Vec<Cmd> {
        self.owners.remove(&doc).map(|mut owner| owner.close()).unwrap_or_default()
    }

    /// The file of the document `doc` changed on disk: it is scanned again (A6W-31).
    pub fn touched(&mut self, doc: u64) -> Vec<Cmd> {
        self.owners.get_mut(&doc).map(Large::touched).unwrap_or_default()
    }

    /// Does `event`; an open gives its number in the command of its scan.
    pub fn event(&mut self, event: LargeEvent) -> Vec<Cmd> {
        match event {
            LargeEvent::Answer(msg) => self.update(msg),
            LargeEvent::Open { path, shape } => self.open(path, shape).1,
            LargeEvent::Show { doc, view } => self.show(doc, view),
            LargeEvent::Ahead { doc, lines } => self.ahead(doc, lines),
            LargeEvent::Touched(doc) => self.touched(doc),
            LargeEvent::Close(doc) => self.close(doc),
            LargeEvent::View { path, shape, height } => self.view(path, shape, height),
            LargeEvent::Move { by, height } => self.moved(Some(by), height),
            LargeEvent::Fit { height } => self.moved(None, height),
            LargeEvent::Hide => self.view.take().map(|view| self.close(view.doc())).unwrap_or_default(),
        }
    }

    /// The read view of the large document that the note pane shows.
    pub fn shown(&self) -> Option<&View> {
        self.view.as_ref()
    }

    /// The rows of the `height` lines of the view from its top, with the words of the last
    /// failure of its owner.
    pub fn rows(&self, height: usize) -> Option<(Vec<Row<'_>>, Option<&str>)> {
        let view = self.view.as_ref()?;
        let owner = self.owners.get(&view.doc())?;
        Some((owner.rows(view.top()..view.top() + height), owner.failed()))
    }

    /// The view of the document at `path`: a new owner, unless the view shows it already; the
    /// owner of another view closes.
    fn view(&mut self, path: PathBuf, shape: Shape, height: usize) -> Vec<Cmd> {
        if self.view.as_ref().is_some_and(|view| view.path() == path) {
            return self.moved(None, height);
        }
        let mut cmds = self.view.take().map(|view| self.close(view.doc())).unwrap_or_default();
        let (doc, scan) = self.open(path.clone(), shape);
        let view = View::new(doc, path, height);
        cmds.extend(scan);
        cmds.extend(self.show(doc, view.lines()));
        self.view = Some(view);
        cmds
    }

    /// The view after the move `by`, or after a new height of the screen: the owner reads what no
    /// window holds of the new view. A view that stays asks for nothing; before the first scan
    /// ends, the view does not move.
    fn moved(&mut self, by: Option<Move>, height: usize) -> Vec<Cmd> {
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

    /// An answer of the runtime goes to the owner of its document; an answer for a document that
    /// closed is dropped.
    pub fn update(&mut self, msg: LargeMsg) -> Vec<Cmd> {
        self.owners.get_mut(&msg.doc()).map(|owner| owner.update(msg)).unwrap_or_default()
    }
}

#[cfg(test)]
#[path = "registry_tests.rs"]
mod tests;
