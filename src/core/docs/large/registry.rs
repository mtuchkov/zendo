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

use super::editing::Edit;
use super::view::{Move, View};
use super::{Large, News, Out, Row, Saved, Writing};
use crate::text::windows::Shape;

/// A message of the large documents (COMP-5): an answer of the runtime, or what a view asks.
#[derive(Debug)]
pub enum Msg {
    News(News),
    Open { path: PathBuf, shape: Shape },
    Show { doc: u64, view: Range<usize> },
    Ahead { doc: u64, lines: Range<usize> },
    /// The watch of the disk tells that the file of `doc` changed.
    Touched(u64),
    /// The document `doc`, which the view shows, opens again: it is scanned again, and the place
    /// of the open waits for that scan (A6W-120).
    Reopen(u64),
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

/// A step of write mode on a large document (DOC-32).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Start,
    /// Write mode ends; the edits stay until their save ends.
    Stop,
    Edit(Edit),
    Save,
    /// The edits that cannot be saved go (A6W-102).
    Drop,
    /// The user was told that a second esc or quit drops the edits that are not saved.
    Warn,
}

#[derive(Debug, Default)]
pub struct LargeDocs {
    /// The number of the next document.
    next: u64,
    owners: BTreeMap<u64, Large>,
    /// The read view of the large document that the note pane shows.
    view: Option<View>,
    /// The documents that the note pane left while their save ran: each stays, with its draft,
    /// until its saves and the scans after them end (A6W-131); the exit waits for them (WRITE-7).
    leaving: BTreeSet<u64>,
    drops: u64,
}

impl LargeDocs {
    /// Opens the document at `path`: its number, and the command of its scan.
    pub fn open(&mut self, path: PathBuf, shape: Shape) -> (u64, Vec<Out>) {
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
    pub fn show(&mut self, doc: u64, view: Range<usize>) -> Vec<Out> {
        self.owners.get_mut(&doc).map(|owner| owner.show(view)).unwrap_or_default()
    }

    /// The view of the document `doc` will show `lines` soon: read them ahead.
    pub fn ahead(&mut self, doc: u64, lines: Range<usize>) -> Vec<Out> {
        self.owners.get_mut(&doc).map(|owner| owner.ahead(lines)).unwrap_or_default()
    }

    /// The document `doc` closes: its owner goes, and the requests that wait are cancelled.
    pub fn close(&mut self, doc: u64) -> Vec<Out> {
        self.owners.remove(&doc).map(|mut owner| owner.close()).unwrap_or_default()
    }

    /// The file of the document `doc` changed on disk: it is scanned again (A6W-31).
    pub fn touched(&mut self, doc: u64) -> Vec<Out> {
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
            Msg::Touched(doc) => self.touched(doc),
            Msg::Reopen(doc) => self.reopen(doc),
            Msg::Close(doc) => self.close(doc),
            Msg::Move { by, height } => self.moved(Some(by), height),
            Msg::Fit { height } => self.moved(None, height),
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

    /// An answer of the runtime goes to the owner of its document; an answer for a document that
    /// closed is dropped. The answer of a save gets the lines of the view (`Large::saved`). A
    /// document that the note pane left closes once no save of it runs; edits that its saves
    /// could not write go, and the status line says so (A6W-131).
    fn answer(&mut self, msg: News) -> Vec<Out> {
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
    pub fn writing(&self) -> Option<&Writing> {
        self.owners.get(&self.view.as_ref()?.doc())?.writing()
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
    pub fn shown_owner(&self) -> Option<&Large> {
        self.owners.get(&self.view.as_ref()?.doc())
    }

    /// The times that edits of a document that closed were dropped, each with its words.
    pub fn drops(&self) -> u64 {
        self.drops
    }

    /// A step of write mode on the document of the view: the cursor moves with an edit, and the
    /// owner reads the lines of the view; a step that does not go says why.
    fn write(&mut self, step: Step, height: usize) -> Vec<Out> {
        let Some(view) = self.view.as_mut() else { return Vec::new() };
        let Some(owner) = self.owners.get_mut(&view.doc()) else { return Vec::new() };
        let cmds = match step {
            Step::Start => owner.start_write().err().map(|why| vec![Out::Flash(why.into())]).unwrap_or_default(),
            Step::Stop | Step::Warn => {
                owner.writing.iter_mut().for_each(|writing| if step == Step::Stop { writing.on = false } else { writing.warned = true });
                Vec::new()
            }
            Step::Save => return owner.save(),
            Step::Drop => {
                owner.drop_edits();
                Vec::new()
            }
            Step::Edit(edit) => match owner.edit(view.row(), edit) {
                Ok((row, col)) => {
                    view.moved(Some(Move::Lines(row as isize - view.row() as isize)), height, owner.lines().unwrap_or(0));
                    owner.writing.iter_mut().for_each(|writing| writing.col = col);
                    Vec::new()
                }
                Err(why) => vec![Out::Flash(why.into())],
            },
        };
        let (doc, shown) = (view.doc(), view.lines());
        cmds.into_iter().chain(self.show(doc, shown)).collect()
    }

    /// The note pane shows another document: the owner of the view closes. Its edits that are not
    /// saved go to the save first, and the exit waits for its answer (WRITE-7); edits that cannot
    /// be saved over the file on the disk go, and the status line says so (A6W-102).
    fn hide(&mut self) -> Vec<Out> {
        let Some(view) = self.view.take() else { return Vec::new() };
        let doc = view.doc();
        let mut outs = Vec::new();
        if let Some(owner) = self.owners.get_mut(&doc) {
            outs.extend(owner.save());
            // A save runs: the document stays until it and the scan after it end, and the edits
            // typed meanwhile are saved after them (A6W-131).
            if !settled(owner) {
                self.leaving.insert(doc);
                return outs;
            }
            // Edits that cannot be saved over the file, or that wait for a scan that failed, go.
            if owner.writing().is_some_and(Writing::lost_on_close) {
                outs.push(dropped(&mut self.drops, owner));
            }
        }
        outs.extend(self.close(doc));
        outs
    }
}

/// Whether `owner` waits for nothing before it closes: no save of it runs, or its draft waits for
/// the scan after a save while no scan runs, as that scan failed, also after its tries, and a
/// document that does not show is not scanned again (A6W-150, A6W-170).
fn settled(owner: &Large) -> bool {
    let stuck = owner.writing().is_some_and(Writing::waits_for_scan) && !owner.scanning();
    !owner.writing().is_some_and(Writing::saving) || stuck
}

/// The words of edits of `owner` that are dropped: they could not be saved over the file.
fn dropped(drops: &mut u64, owner: &Large) -> Out {
    *drops += 1;
    let name = owner.path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    Out::Flash(format!("{name}: the edits that were not saved are dropped: they could not be saved over the file on the disk"))
}

#[cfg(test)]
#[path = "registry_tests.rs"]
mod tests;
