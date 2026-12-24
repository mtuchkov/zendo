//! The geometry of the read view of the open document in the model (DOC-2): the head rows and the
//! blocks of the body with their rows after the wrap, with no style of the theme (DOC-3). `update`
//! renders again only the blocks that changed (DOC-7), and the lines of a code file (DOC-8); a
//! change of read mode puts the rows of the whole document together from the rows of before and
//! the blocks that changed (`geometry_make.rs`).
use crate::core::ui;
use crate::text::code;
use crate::text::editor::Editor;
use crate::text::markdown::{Kept, Live, Mark};
use std::mem;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// The rows of the read view of a document at one width.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Geometry {
    /// What the rows are of: the document, its text, its head and the width.
    pub key: u64,
    /// The rows as plain text, in chunks: a change of the rows of a window moves no row after
    /// it (BUDGET-1).
    pub text: Column<String>,
    /// The row of each source line.
    pub rows: Vec<usize>,
    /// The rows of the head above the text: the title, the date, the recap.
    pub head: usize,
    /// Whether each row is code, whose spaces and bars are text; the head is not (NOTE-28).
    pub code: Column<bool>,
    /// Whether each row is a row of an annotation, which the cursor goes over (DOC-19, DOC-22).
    pub note: Column<bool>,
    /// After a render of a window under the same text: the key of the rows before it, and the
    /// first row that it changed; the rows above it are the same (DOC-25).
    pub kept: Option<(u64, usize)>,
    /// The update or render of the blocks that the rows are of (`Remade::number`): the next
    /// change takes the rows that stay from them; none for rows of no blocks.
    pub blocks: Option<usize>,
}

/// The document of the read view: its blocks, its head and the key of its rows. A change of read
/// mode makes its geometry; write mode makes none.
pub struct Document {
    path: PathBuf,
    kept: Kept,
    key: u64,
    /// The stamp of the text of read mode that the blocks are of, as the sender named it.
    body: Option<u64>,
    /// The version of the editor whose lines the blocks are of; none for a text of another source.
    version: Option<u64>,
    head: Vec<String>,
    /// The renders of the blocks that were not current since the key came (DOC-25).
    extended: usize,
    geometry: Rc<Geometry>,
    /// Write mode: the rows of read mode before it, which the way back keeps where the blocks
    /// stay (BUDGET-1).
    read_rows: Option<Rc<Geometry>>,
    /// The geometries made so far: a test counts the work of a change.
    made: usize,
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
    pub(in crate::core) fn update(before: Option<Document>, change: Change) -> Document {
        let Change {
            key,
            path,
            src,
            body,
            width,
            head,
            limit,
            live,
        } = change;
        // No lines with the stamp of the text of before: a new head or width of that text, which
        // is not compared or copied (BUDGET-1).
        let same = src.is_empty()
            && body.is_some_and(|b| {
                before
                    .as_ref()
                    .is_some_and(|d| d.path == path && d.body == Some(b.stamp))
            });
        let text = if same { Text::Same } else { Text::Lines(&src) };
        Self::changed(
            before,
            text,
            Change {
                key,
                path,
                src: Vec::new(),
                body,
                width,
                head,
                limit,
                live,
            },
        )
    }

    /// Read mode of the text that the editor `editor` of the note pane holds, as `update`: the
    /// editor names the lines that changed since the version of the blocks, as in write mode, and
    /// no other line is compared or copied (DOC-1, BUDGET-1).
    pub(in crate::core) fn held(
        before: Option<Document>,
        change: Change,
        editor: &Editor,
    ) -> Document {
        Self::changed(before, Text::Held(editor), change)
    }

    /// The document `path` with the lines of the editor `editor` at `width`, as `update`: when the
    /// blocks are of an earlier version of the editor, the editor names the lines that changed
    /// since, and no other line is compared or copied (DOC-7, BUDGET-1).
    pub(in crate::core) fn written(
        before: Option<Document>,
        change: Change,
        editor: &Editor,
    ) -> Document {
        Self::changed(before, Text::Editor(editor), change)
    }

    fn changed(before: Option<Document>, text: Text, change: Change) -> Document {
        let Change {
            key,
            path,
            body,
            width,
            head,
            limit,
            live,
            ..
        } = change;
        // A new note, with no file yet, is a note (FLOAT-17).
        let code =
            !path.as_os_str().is_empty() && (code::is_code(&path) || body.is_some_and(|b| b.plain));
        let fresh = || {
            (if code {
                Kept::code(&code::lang_of(&path))
            } else {
                Kept::new(true)
            })
            .named(&path)
        };
        let (made, lives) = before
            .as_ref()
            .map_or((0, 0), |d| (d.geometries(), d.lives));
        let same = before
            .as_ref()
            .filter(|d| d.key == key && d.path == path)
            .map(|d| d.extended);
        // A note that grows past the budget, or shrinks under it, renders anew in its kind.
        let mut before = before.filter(|d| d.path == path && d.kept.is_code() == code);
        let since = before.as_ref().and_then(|d| d.version);
        // The rows of read mode of before: of the read view, or kept through write mode.
        let base = before.as_mut().and_then(|d| {
            Some(mem::take(&mut d.geometry))
                .filter(|g| g.blocks.is_some())
                .or_else(|| d.read_rows.take())
        });
        let mut kept = before.map_or_else(fresh, |d| d.kept);
        // Write mode shows no annotation (DOC-19).
        let (read, editor) = match text {
            Text::Editor(e) => (false, Some(e)),
            Text::Held(e) => (true, Some(e)),
            _ => (true, None),
        };
        kept.show_annotations(read);
        let below_head = |rows: Range<usize>| {
            rows.start.saturating_sub(head.len())..rows.end.saturating_sub(head.len())
        };
        // Write mode shows the source: no comment of documentation renders (FILES-23, FILES-119).
        kept.show_comments(read, limit.clone().map(below_head));
        let extended =
            Document::render(&mut kept, text, (limit.map(below_head), same), width, since);
        let (version, body) = (
            editor.map(Editor::version),
            body.filter(|_| read).map(|b| b.stamp),
        );
        let (geometry, read_rows) = make::rows_of(&mut kept, base, &head, (key, extended), read);
        let made = made + usize::from(read);
        let mut d = Document {
            path,
            kept,
            key,
            body,
            version,
            head,
            extended,
            geometry,
            read_rows,
            made,
            live: None,
            lives,
        };
        d.relive(live);
        d
    }

    /// The blocks of `kept` for a change to `text`: the rows `rows` of the same key extend its blocks,
    /// `same` times extended before; else the rows above them are skimmed, and the text renders up to
    /// their end. How often the blocks are extended now.
    fn render(
        kept: &mut Kept,
        text: Text,
        (rows, same): (Option<Range<usize>>, Option<usize>),
        width: usize,
        since: Option<u64>,
    ) -> usize {
        match (rows, same) {
            (Some(rows), Some(n)) => {
                kept.extend(rows);
                n + 1
            }
            (rows, _) => {
                // The rows above the screen that are not current are skimmed (D16-8).
                rows.iter().for_each(|r| kept.skim_above(r.start));
                let limit = rows.map(|r| r.end);
                match text {
                    Text::Same => kept.rekey(width, limit),
                    Text::Lines(src) => kept.update(src, width, limit),
                    Text::Editor(e) | Text::Held(e) => kept.update_lines(
                        &e.lines,
                        since
                            .and_then(|v| e.touched_since(v))
                            .map(|s| (s.same, s.after)),
                        width,
                        limit,
                    ),
                }
                0
            }
        }
    }

    /// Write mode: the document with the live block of the cursor line `cursor`, with that line as
    /// source when `raw` (DOC-7, MODEL-7).
    pub(in crate::core) fn with_live(mut self, at: (usize, bool)) -> Document {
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
    pub(in crate::core) fn of(path: PathBuf, kept: Kept) -> Document {
        Document {
            path,
            kept,
            key: Geometry::default().key,
            body: None,
            version: None,
            head: Vec::new(),
            extended: 0,
            geometry: Rc::default(),
            read_rows: None,
            made: 0,
            live: None,
            lives: 0,
        }
    }

    /// The file of the document.
    pub fn path(&self) -> &Path {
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

    /// The stamp of the text of read mode that the blocks are of, as the change named it: none for
    /// a text of write mode or with no stamp.
    pub fn body(&self) -> Option<u64> {
        self.body
    }

    /// The rows of the document, made by the change that made it: empty in write mode, whose view
    /// reads the blocks (DOC-2, DOC-10).
    pub fn geometry(&self) -> &Rc<Geometry> {
        &self.geometry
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
        self.made
    }

    /// The blocks rendered so far: a test counts the work of an edit (DOC-7).
    pub fn renders(&self) -> usize {
        self.kept.renders()
    }
}

#[cfg(test)]
#[path = "geometry_tests.rs"]
mod tests;

#[path = "geometry_make.rs"]
mod make;

#[path = "geometry_column.rs"]
mod column;
pub use column::{Column, Flags, LineRows, Texts};

#[path = "geometry_map.rs"]
mod map;
pub use map::{say_row, shown_to_source_in, source_to_shown_in};

#[path = "geometry_notes.rs"]
mod notes;
pub use notes::{Annotated, Comments, Moved};

/// The key of the rows of the text of `key` after `extended` renders of a window: the rows of one
/// text change when the blocks that are not current render (DOC-25), and the place of the cursor
/// in the text goes on to the new rows.
fn rows_key(key: u64, extended: usize) -> u64 {
    if extended == 0 {
        key
    } else {
        ui::stamp((key, extended))
    }
}

/// The source of the text of a change: lines, the text of before, the editor that holds the text
/// of read mode, or the editor of write mode.
#[derive(Clone, Copy)]
enum Text<'a> {
    Lines(&'a [(String, Mark)]),
    Same,
    Held(&'a Editor),
    Editor(&'a Editor),
}

/// The stamp of the text of read mode, and whether it is the text that the editor of the note pane
/// holds, which the change then reads from that editor (DOC-1); `plain`: the text is larger than
/// the budget of the windows of a document, and shows as plain rows, as code does: no markdown
/// work in the size of the text (A6W-121).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Body {
    pub stamp: u64,
    pub held: bool,
    pub plain: bool,
}

/// A new text, head or width of the document of the read view; write mode takes the text of the
/// editor, and its `src` is empty.
#[derive(Clone, Debug)]
pub struct Change {
    pub key: u64,
    pub path: PathBuf,
    pub src: Vec<(String, Mark)>,
    /// The stamp of the text of read mode, when the sender knows it: with the stamp of the text of
    /// before and no `src`, the change is a new head or width of that text, and no line is compared
    /// or copied (BUDGET-1).
    pub body: Option<Body>,
    pub width: usize,
    pub head: Vec<String>,
    /// The rows from the top that must be current: the screen and the margin, a screen above it
    /// too; an edit renders up to their end; none for all of them (DOC-10, DOC-25).
    pub limit: Option<Range<usize>>,
    /// Write mode: the source line of the cursor, and whether it shows as source; the model renders
    /// its block live (DOC-7). None in read mode.
    pub live: Option<(usize, bool)>,
}
