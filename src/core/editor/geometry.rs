//! The geometry of the read view of the open document in the model (DOC-2): the head rows and the
//! blocks of the body with their rows after the wrap, with no style of the theme (DOC-3). `update`
//! renders again only the blocks that changed (DOC-7), and the lines of a code file (DOC-8); the
//! rows of the whole document are put together only for a reader that asks.
use crate::text::editor::Editor;
use crate::text::markdown::{Kept, Live, Mark};
use std::cell::{Cell, OnceCell, RefCell};
use std::rc::Rc;

/// The rows of the read view of a document at one width.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Geometry {
    /// What the rows are of: the document, its text, its head and the width.
    pub key: u64,
    /// The rows as plain text.
    pub text: Vec<String>,
    /// The row of each source line.
    pub rows: Vec<usize>,
    /// The words of prose of each row.
    pub words: Vec<usize>,
    /// The rows of the head above the text: the title, the date, the recap.
    pub head: usize,
    /// The source line and the char where each row starts, one for each row; none on the head
    /// (NOTE-31), and none in the rows of the cache of the view, which stand in for a stale model.
    pub starts: Vec<Option<(usize, usize)>>,
    /// Whether each row is code, whose spaces and bars are text; the head is not (NOTE-28).
    pub code: Vec<bool>,
    /// After a render of a window under the same text: the key of the rows before it, and the
    /// first row that it changed; the rows above it are the same (DOC-25).
    pub kept: Option<(u64, usize)>,
}

/// The document of the read view: its blocks, its head and the key of its rows. Its geometry is
/// made when a reader asks for it, once for each change: write mode asks for none.
pub struct Document {
    path: std::path::PathBuf,
    kept: Kept,
    key: u64,
    /// The version of the editor whose lines the blocks are of; none for a text of another source.
    version: Option<u64>,
    head: Vec<String>,
    /// The renders of the blocks that were not current since the key came (DOC-25).
    extended: usize,
    geometry: OnceCell<Rc<Geometry>>,
    /// The geometry of the document of before: the next one keeps its rows that are the same.
    base: RefCell<Option<Rc<Geometry>>>,
    /// The geometries made so far: a test counts the work of a change.
    made: Cell<usize>,
    /// Write mode: the block of the cursor line with that line as source (DOC-7, MODEL-7), and the
    /// live blocks rendered so far, which a test counts.
    live: Option<Live>,
    lives: usize,
}

impl Document {
    /// The document `path` with the body `src` at `width`, under the head rows `head`: the blocks
    /// of the document of before stay where they are the same: an edit renders up to the end of the
    /// rows that must be current, and the same key makes each block of those rows current (DOC-10,
    /// DOC-25).
    pub(crate) fn update(before: Option<Document>, change: Change) -> Document {
        let Change { key, path, src, width, head, limit, live } = change;
        Self::changed(before, Text::Lines(&src), Change { key, path, src: Vec::new(), width, head, limit, live })
    }

    /// The document `path` with the lines of the editor `editor` at `width`, as `update`: when the
    /// blocks are of an earlier version of the editor, the editor names the lines that changed
    /// since, and no other line is compared or copied (DOC-7, BUDGET-1).
    pub(crate) fn written(before: Option<Document>, change: Change, editor: &Editor) -> Document {
        Self::changed(before, Text::Editor(editor), change)
    }

    fn changed(before: Option<Document>, text: Text, change: Change) -> Document {
        let Change { key, path, width, head, limit, live, .. } = change;
        // A new note, with no file yet, is a note (FLOAT-17).
        let code = !path.as_os_str().is_empty() && crate::text::code::is_code(&path);
        let fresh = || (if code { Kept::code(&crate::text::code::lang_of(&path)) } else { Kept::new(true) }).named(&path);
        let (made, lives) = before.as_ref().map_or((0, 0), |d| (d.geometries(), d.lives));
        let same = before.as_ref().filter(|d| d.key == key && d.path == path).map(|d| d.extended);
        let mut before = before.filter(|d| d.path == path);
        let since = before.as_ref().and_then(|d| d.version);
        let base = before.as_mut().and_then(|d| d.geometry.take());
        let mut kept = before.map_or_else(fresh, |d| d.kept);
        let body = |rows: std::ops::Range<usize>| rows.start.saturating_sub(head.len())..rows.end.saturating_sub(head.len());
        let extended = match (limit.map(body), same) {
            (Some(rows), Some(n)) => {
                kept.extend(rows);
                n + 1
            }
            (rows, _) => {
                // The rows above the screen that are not current are skimmed (D16-8).
                rows.iter().for_each(|r| kept.skim_above(r.start));
                let limit = rows.map(|r| r.end);
                match text {
                    Text::Lines(src) => kept.update(src, width, limit),
                    Text::Editor(e) => kept.update_lines(&e.lines, since.and_then(|v| e.touched_since(v)).map(|s| (s.same, s.after)), width, limit),
                }
                0
            }
        };
        let version = match text {
            Text::Lines(_) => None,
            Text::Editor(e) => Some(e.version()),
        };
        let mut d = Document { path, kept, key, version, head, extended, geometry: OnceCell::new(), base: RefCell::new(base), made: Cell::new(made), live: None, lives };
        d.relive(live);
        d
    }

    /// Write mode: the document with the live block of the cursor line `cursor`, with that line as
    /// source when `raw` (DOC-7, MODEL-7).
    pub(crate) fn with_live(mut self, at: (usize, bool)) -> Document {
        self.relive(Some(at));
        self
    }

    /// Write mode: the live block of the cursor line `cursor`, with that line as source when `raw`,
    /// rendered again from the blocks as they are now; none in read mode (DOC-7, MODEL-7).
    fn relive(&mut self, at: Option<(usize, bool)>) {
        self.live = at.and_then(|(cursor, raw)| self.kept.live(cursor, raw));
        self.lives += usize::from(self.live.is_some());
    }

    /// The live block of write mode, with the cursor line as source.
    pub fn live(&self) -> Option<&Live> {
        self.live.as_ref()
    }

    /// The live blocks rendered so far: a test counts the work of a key (DOC-7).
    pub fn live_renders(&self) -> usize {
        self.lives
    }

    /// The document `path` with the blocks that its open made: its geometry comes with the first
    /// change, which finds the blocks the same (DOC-9).
    pub(crate) fn of(path: std::path::PathBuf, kept: Kept) -> Document {
        let geometry = OnceCell::from(Rc::new(Geometry::default()));
        Document { path, kept, key: Geometry::default().key, version: None, head: Vec::new(), extended: 0, geometry, base: RefCell::default(), made: Cell::new(0), live: None, lives: 0 }
    }

    /// The file of the document.
    pub fn path(&self) -> &std::path::Path {
        &self.path
    }

    /// The version of the editor whose lines the blocks are of: none for a text of another source.
    pub fn version(&self) -> Option<u64> {
        self.version
    }

    /// The renders of the blocks that were not current under this key: a view keys its rows by it
    /// (DOC-25).
    pub fn generation(&self) -> usize {
        self.extended
    }

    /// The key of the rows: what they are of, with no geometry made.
    pub fn key(&self) -> u64 {
        self.key
    }

    /// The rows of the document: made on the first call after a change.
    pub fn geometry(&self) -> &Rc<Geometry> {
        self.geometry.get_or_init(|| {
            self.made.set(self.made.get() + 1);
            Rc::new(self.make())
        })
    }

    /// The head rows, then the rows of the blocks: the rows that are the same as the ones of the
    /// geometry of before at its start and at its end are taken from it, with no copy when no
    /// reader holds it (D22-3).
    fn make(&self) -> Geometry {
        let (kept, first) = (&self.kept, self.head.len());
        let text = patched(self.base.take(), self.head.iter().chain(kept.text_rows()), first + kept.totals().0);
        let rows = kept.rows().into_iter().map(|r| r + first).collect();
        let words = std::iter::repeat_n(0, first).chain(kept.words()).collect();
        let starts = std::iter::repeat_n(None, first).chain(kept.starts()).collect();
        let code = std::iter::repeat_n(false, first).chain(kept.code_rows()).collect();
        let kept = (self.extended > 0).then(|| (rows_key(self.key, self.extended - 1), first + self.kept.changed()));
        Geometry { key: rows_key(self.key, self.extended), text, rows, words, head: first, starts, code, kept }
    }

    /// The blocks of the body, for a view that reads them block by block (DOC-10). Their rows are
    /// rows of the body: the first is the row under the head, `head_rows` rows from the top.
    pub fn kept(&self) -> &Kept {
        &self.kept
    }

    /// The rows of the head above the body, with no geometry made (DOC-10).
    pub fn head_rows(&self) -> usize {
        self.head.len()
    }

    /// The rows of the head as plain text, with no geometry made (DOC-10).
    pub fn head(&self) -> &[String] {
        &self.head
    }

    /// The geometries made so far: a test counts the work of a change (DOC-7).
    pub fn geometries(&self) -> usize {
        self.made.get()
    }

    /// The blocks rendered so far: a test counts the work of an edit (DOC-7).
    pub fn renders(&self) -> usize {
        self.kept.renders()
    }
}

#[cfg(test)]
#[path = "geometry_tests.rs"]
mod tests;

/// The rows `new`, with the rows at their start and at their end that are the rows of the geometry
/// `base` taken from it: moved when no reader holds it, else copied (D22-3).
fn patched<'a>(base: Option<Rc<Geometry>>, new: impl DoubleEndedIterator<Item = &'a String> + Clone, len: usize) -> Vec<String> {
    let Some(base) = base.filter(|b| !b.text.is_empty()) else { return new.cloned().collect() };
    let old = &base.text;
    let same = old.iter().zip(new.clone()).take_while(|(a, b)| a == b).count();
    let after = old.iter().rev().zip(new.clone().rev()).take(old.len().min(len) - same).take_while(|(a, b)| a == b).count();
    let middle = new.skip(same).take(len - same - after).cloned();
    let end = old.len() - after;
    match Rc::try_unwrap(base) {
        Ok(g) => {
            let mut text = g.text;
            text.splice(same..end, middle);
            text
        }
        Err(base) => base.text[..same].iter().cloned().chain(middle).chain(base.text[end..].iter().cloned()).collect(),
    }
}

/// The key of the rows of the text of `key` after `extended` renders of a window: the rows of one
/// text change when the blocks that are not current render (DOC-25), and the place of the cursor
/// in the text goes on to the new rows.
fn rows_key(key: u64, extended: usize) -> u64 {
    if extended == 0 { key } else { crate::core::ui::stamp((key, extended)) }
}

/// The source of the text of a change: lines, or the editor of write mode.
#[derive(Clone, Copy)]
enum Text<'a> {
    Lines(&'a [(String, Mark)]),
    Editor(&'a Editor),
}

/// A new text, head or width of the document of the read view; write mode takes the text of the
/// editor, and its `src` is empty.
#[derive(Clone, Debug)]
pub struct Change {
    pub key: u64,
    pub path: std::path::PathBuf,
    pub src: Vec<(String, Mark)>,
    pub width: usize,
    pub head: Vec<String>,
    /// The rows from the top that must be current: the screen and the margin, a screen above it
    /// too; an edit renders up to their end; none for all of them (DOC-10, DOC-25).
    pub limit: Option<std::ops::Range<usize>>,
    /// Write mode: the source line of the cursor, and whether it shows as source; the model renders
    /// its block live (DOC-7). None in read mode.
    pub live: Option<(usize, bool)>,
}
