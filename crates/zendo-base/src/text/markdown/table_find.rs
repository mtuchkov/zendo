//! Where a table of markdown starts and the lines that it holds (NOTE-47): the pipe table, also
//! without outer pipes, and the simple, multiline and grid tables of pandoc, each read into one
//! model of cells that `table.rs` draws; a caption right before or after a table (NOTE-49).
use super::table_dash::dashed;
use super::table_grid::grid;
use super::{Mark, UnicodeWidthChar, starts_block};
use std::iter;

/// The lines of a text by their index, as a table reads them.
pub(super) trait Source {
    fn line(&self, i: usize) -> Option<&str>;
}

impl Source for [(String, Mark)] {
    fn line(&self, i: usize) -> Option<&str> {
        self.get(i).map(|l| l.0.as_str())
    }
}

impl Source for [String] {
    fn line(&self, i: usize) -> Option<&str> {
        self.get(i).map(String::as_str)
    }
}

impl Source for [&str] {
    fn line(&self, i: usize) -> Option<&str> {
        self.get(i).copied()
    }
}

/// What a source line of a table is: a border (`Top`, `Head` under the head, `Bottom`), a line
/// between two rows (`Gap`), a line of a row of cells (`Band`), a line of the caption, or the blank
/// line between the caption and the table (`Skip`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    Top,
    Head,
    Bottom,
    Gap,
    Band(usize),
    Caption,
    Skip,
}

/// A cell: the lines of its text, whether they are blocks or one paragraph, and the rows (bands)
/// and the columns that it takes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Cell {
    pub(super) text: Vec<String>,
    pub(super) blocks: bool,
    pub(super) row: usize,
    pub(super) rows: usize,
    pub(super) col: usize,
    pub(super) cols: usize,
}

impl Cell {
    /// A cell of one paragraph in one row and one column.
    pub(super) fn one(text: String, row: usize, col: usize) -> Cell {
        Cell {
            text: vec![text],
            blocks: false,
            row,
            rows: 1,
            col,
            cols: 1,
        }
    }
}

/// A table: its columns and their alignment (`l`, `r`, `c`), the rows of its head, its rows, its
/// cells, what each of its source lines is, and its caption.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Model {
    pub(super) cols: usize,
    pub(super) align: Vec<char>,
    pub(super) head: usize,
    pub(super) bands: usize,
    pub(super) cells: Vec<Cell>,
    pub(super) parts: Vec<Part>,
    pub(super) caption: Option<String>,
}

/// The table that starts at the line `i` of `src`, with its caption; in a code fence only a pipe
/// table with outer pipes, as before the tables of pandoc.
pub(super) fn find<S: Source + ?Sized>(src: &S, i: usize, fence: bool) -> Option<Model> {
    Finder::default().find(src, i, fence)
}

/// The reads of the tables of one text from a line on, in order: a grid that is no table starts no
/// grid in the lines of its run after it either, so that its lines are read once (BUDGET-1).
#[derive(Default)]
pub(super) struct Finder {
    grid_end: usize,
}

impl Finder {
    /// The table that starts at the line `i` of `src`, as `find`.
    pub(super) fn find<S: Source + ?Sized>(
        &mut self,
        src: &S,
        i: usize,
        fence: bool,
    ) -> Option<Model> {
        if fence {
            return pipe(src, i, true);
        }
        if !could_start(src, i) {
            return None;
        }
        self.before(src, i)
            .or_else(|| self.body(src, i).map(|m| after(src, i, m)))
    }

    /// The table itself at the line `i`, with no caption.
    fn body<S: Source + ?Sized>(&mut self, src: &S, i: usize) -> Option<Model> {
        pipe(src, i, false)
            .or_else(|| self.grid(src, i))
            .or_else(|| dashed(src, i))
    }

    fn grid<S: Source + ?Sized>(&mut self, src: &S, i: usize) -> Option<Model> {
        if i < self.grid_end {
            return None;
        }
        grid(src, i).map_err(|run| self.grid_end = i + run).ok()
    }

    /// A caption line at `i` right before a table, or with one blank line between them.
    fn before<S: Source + ?Sized>(&mut self, src: &S, i: usize) -> Option<Model> {
        let text = caption(src.line(i)?)?.to_string();
        let blank = src.line(i + 1).is_some_and(|l| l.trim().is_empty());
        let mut m = self.body(src, i + 1 + usize::from(blank))?;
        let lead = iter::once(Part::Caption).chain(blank.then_some(Part::Skip));
        m.parts = lead.chain(m.parts).collect();
        m.caption = Some(text);
        Some(m)
    }
}

/// The cells of the screen that the line `line` takes, as pandoc counts the columns of a table: a
/// wide char takes two, its second one empty; a char of no width goes with the one before it.
pub(super) fn screen(line: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for ch in line.chars() {
        match (ch.width().unwrap_or(1), out.last_mut()) {
            (0, Some(last)) => last.push(ch),
            (w, _) => {
                out.push(ch.to_string());
                out.extend(iter::repeat_n(String::new(), w.saturating_sub(1)));
            }
        }
    }
    out
}

/// Whether a table can start at the line `i`: a quick look at it and at the line after it.
fn could_start<S: Source + ?Sized>(src: &S, i: usize) -> bool {
    let Some(line) = src.line(i) else {
        return false;
    };
    let t = line.trim_start();
    let dashes =
        |l: &str| l.trim_start().starts_with('-') && l.trim().chars().all(|c| c == '-' || c == ' ');
    caption(line).is_some()
        || line.contains('|')
        || t.starts_with('+')
        || dashes(line)
        || src.line(i + 1).is_some_and(dashes)
}

/// Whether a caption or a table starts at the line `i`, read by `finder`, which reads the lines in
/// order: a grid that is no table is read once (BUDGET-1).
fn starts_table<S: Source + ?Sized>(finder: &mut Finder, src: &S, i: usize) -> bool {
    could_start(src, i)
        && (src.line(i).and_then(caption).is_some() || finder.body(src, i).is_some())
}

/// The text of a caption line: `Table: text` or `: text` (NOTE-49).
pub(super) fn caption(line: &str) -> Option<&str> {
    let t = line.trim();
    t.strip_prefix("Table:")
        .or_else(|| t.strip_prefix("table:"))
        .or_else(|| t.strip_prefix(": "))
        .map(str::trim)
        .filter(|c| !c.is_empty())
}

/// The table `m` at `i` with the caption right after it, or after one blank line: the lines of
/// its paragraph, up to a line that starts a block, a caption or a table. A line that only looks
/// like the start of a table, by the line after it, stays in the paragraph: the paragraph ends
/// where its block ends, also when the blocks of the text render one by one (DOC-16).
fn after<S: Source + ?Sized>(src: &S, i: usize, mut m: Model) -> Model {
    let end = i + m.parts.len();
    let blank = src.line(end).is_some_and(|l| l.trim().is_empty());
    let first = end + usize::from(blank);
    let Some(text) = src.line(first).and_then(caption) else {
        return m;
    };
    let mut finder = Finder::default();
    let more = (first + 1..)
        .take_while(|&k| {
            src.line(k).is_some_and(|l| {
                !starts_block(l.trim_start()) && !starts_table(&mut finder, src, k)
            })
        })
        .count();
    let rest = (first + 1..first + 1 + more)
        .filter_map(|k| src.line(k))
        .map(str::trim);
    m.caption = Some(iter::once(text).chain(rest).collect::<Vec<_>>().join(" "));
    m.parts.extend(
        blank
            .then_some(Part::Skip)
            .into_iter()
            .chain(iter::repeat_n(Part::Caption, 1 + more)),
    );
    m
}

/// Whether the line is the separator row of a pipe table with outer pipes.
pub(super) fn is_separator(t: &str) -> bool {
    let t = t.trim();
    t.starts_with('|') && t.contains('-') && t.chars().all(|c| matches!(c, '|' | '-' | ':' | ' '))
}

/// Whether the line is the separator row of a pipe table, with outer pipes or none.
fn pipe_separator(t: &str) -> bool {
    let t = t.trim();
    t.contains('-') && t.contains('|') && t.chars().all(|c| matches!(c, '|' | '-' | ':' | ' '))
}

/// The cells of a row of a pipe table, between its unescaped pipes.
pub(super) fn cells(t: &str) -> Vec<String> {
    let t = t.trim();
    let t = t.strip_prefix('|').unwrap_or(t);
    let t = t.strip_suffix('|').unwrap_or(t);
    let mut out = vec![String::new()];
    let mut esc = false;
    for c in t.chars() {
        match c {
            '\\' if !esc => esc = true,
            '|' if !esc => out.push(String::new()),
            c => {
                if esc && c != '|' {
                    out.last_mut().expect("one cell").push('\\');
                }
                out.last_mut().expect("one cell").push(c);
                esc = false;
            }
        }
    }
    out.into_iter().map(|c| c.trim().to_string()).collect()
}

/// A pipe table at the line `i`: a row over a separator row, and the rows after them. With outer
/// pipes, each row starts with a pipe; with none, each row is a line with a pipe.
fn pipe<S: Source + ?Sized>(src: &S, i: usize, fence: bool) -> Option<Model> {
    let (head, sep) = (src.line(i)?, src.line(i + 1)?);
    let outer = head.trim_start().starts_with('|');
    let ok = if fence {
        outer && is_separator(sep)
    } else if outer {
        is_separator(sep) || pipe_separator(sep)
    } else {
        head.contains('|') && pipe_separator(sep) && !super::fence::is_fence(head)
    };
    if !ok {
        return None;
    }
    let row_ok = |l: &str| {
        if outer {
            l.trim_start().starts_with('|')
        } else {
            !l.trim().is_empty() && l.contains('|') && !super::fence::is_fence(l)
        }
    };
    let end = (i + 2..)
        .find(|&k| !src.line(k).is_some_and(row_ok))
        .unwrap_or(i + 2);
    let align: Vec<char> = cells(sep)
        .iter()
        .map(|c| colons(c.starts_with(':'), c.ends_with(':')))
        .collect();
    let rows: Vec<Vec<String>> = iter::once(i)
        .chain(i + 2..end)
        .filter_map(|k| src.line(k))
        .map(cells)
        .collect();
    let cols = rows
        .iter()
        .map(Vec::len)
        .max()
        .unwrap_or(0)
        .max(align.len());
    let cells = rows
        .iter()
        .enumerate()
        .flat_map(|(r, row)| {
            (0..cols).map(move |c| Cell::one(row.get(c).cloned().unwrap_or_default(), r, c))
        })
        .collect();
    let parts = [Part::Band(0), Part::Head]
        .into_iter()
        .chain((1..rows.len()).map(Part::Band))
        .collect();
    Some(Model {
        cols,
        align,
        head: 1,
        bands: rows.len(),
        cells,
        parts,
        caption: None,
    })
}

/// The alignment of a column by the colons at the start and at the end of its separator.
pub(super) fn colons(start: bool, end: bool) -> char {
    match (start, end) {
        (true, true) => 'c',
        (false, true) => 'r',
        _ => 'l',
    }
}

#[cfg(test)]
#[path = "table_find_tests.rs"]
mod tests;
