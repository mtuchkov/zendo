//! Tables with solid borders that fit the width, the body rows striped (NOTE-2, NOTE-34): each form
//! of table, read into one model (`table_find.rs`), is drawn here the same way (NOTE-46).
use super::table_find::{Model, Part, find};
use super::{HashMap, Logical, Mark, Row, count_words, join, logicals, raw_inked, split};
use std::ops::Range;

pub(super) use super::table_find::is_separator;
use crate::text::editor;

/// How far the stripe of a table row goes from the page color to the text color (NOTE-34).
pub const TABLE_STRIPE: f32 = 0.05;

pub(super) struct Table {
    pub(super) lines: Vec<Row>,
    /// For each source line of the table, its first rendered row.
    pub(super) rows: Vec<usize>,
    /// For each rendered row, the source line of the table and the char where it starts.
    pub(super) starts: Vec<Option<(usize, usize)>>,
}

/// The table of the lines `src`, which hold one table from their first line, drawn at `width`;
/// in write mode the line `raw` and the other lines of its row show as source (NOTE-30, NOTE-51).
/// `every_line`: each source line gets a row at least, as a line of a comment needs (FILES-121).
/// None when they hold no table, or when it does not fit even with narrow columns.
pub(super) fn table_at(
    src: &[&str],
    fence: bool,
    width: usize,
    raw: Option<usize>,
    every_line: bool,
) -> Option<Table> {
    let m = find(src, 0, fence)?;
    let canvas = super::table_draw::Canvas::new(&m, width, every_line)?;
    let mut t = Table {
        lines: Vec::new(),
        rows: vec![0; m.parts.len()],
        starts: Vec::new(),
    };
    let body = |p: &Part| !matches!(p, Part::Caption | Part::Skip);
    let first = m.parts.iter().position(body)?;
    let last = m.parts.iter().rposition(body)?;
    let (mut deferred, mut top) = (false, 0);
    let units = units(&m.parts);
    let shown = raw.map_or(0..0, |r| raw_lines(&units, r));
    for (range, part) in units {
        if range.start == first {
            top = t.lines.len();
        }
        if range.start == first && part != Part::Top {
            t.push(canvas.rule(None, Some(0)), None);
        }
        let line = t.lines.len();
        range.clone().for_each(|k| t.rows[k] = line);
        if shown.contains(&range.start) {
            range.clone().for_each(|k| t.raw(src[k], k, width));
        } else if part == Part::Caption && range.start < first && !every_line {
            deferred = true;
        } else {
            t.part(&canvas, &m, range.clone(), part);
        }
        // The row of dashes under a head with no body starts at the bottom border, but when it shows
        // as source (NOTE-30).
        if range.end - 1 == last && part != Part::Bottom {
            let start =
                (part == Part::Head && !shown.contains(&range.start)).then_some((range.start, 0));
            t.push(canvas.rule(m.bands.checked_sub(1), None), start);
        }
    }
    if deferred {
        // The caption before the table shows under it; its line starts at the top border that no
        // line of the source draws, so that the starts of the rows keep the order of the source
        // (NOTE-30, NOTE-32). A top border of its own keeps its start, and the caption has none.
        if t.starts[top].is_none() {
            t.starts[top] = Some((0, 0));
        }
        canvas
            .caption()
            .into_iter()
            .for_each(|row| t.push(row, None));
    }
    Some(t)
}

/// The source lines that show as source in write mode with the cursor on the line `r`: its run,
/// with the borders or the blank lines right around a row of cells, and the blank line between a
/// caption and its table, so that the cursor reaches each line (NOTE-30, NOTE-51).
fn raw_lines(units: &[(Range<usize>, Part)], r: usize) -> Range<usize> {
    let Some(k) = units.iter().position(|(range, _)| range.contains(&r)) else {
        return r..r + 1;
    };
    let (range, part) = &units[k];
    let around: &[Part] = match part {
        Part::Band(_) => &[Part::Gap],
        Part::Caption => &[Part::Skip],
        _ => &[],
    };
    let near = |i: Option<usize>| {
        i.and_then(|i| units.get(i))
            .filter(|(_, p)| around.contains(p))
            .map(|(range, _)| range.clone())
    };
    near(k.checked_sub(1)).map_or(range.start, |r| r.start)
        ..near(Some(k + 1)).map_or(range.end, |r| r.end)
}

/// The runs of the source lines of a table with the same part: a row of cells, a border, a caption.
fn units(parts: &[Part]) -> Vec<(Range<usize>, Part)> {
    let mut out: Vec<(Range<usize>, Part)> = Vec::new();
    for (k, &p) in parts.iter().enumerate() {
        match out.last_mut() {
            Some((r, q)) if *q == p && !matches!(p, Part::Gap | Part::Skip) => r.end = k + 1,
            _ => out.push((k..k + 1, p)),
        }
    }
    out
}

/// The row of each source line, the start of each row, and the row and the words of each source
/// line, of a render.
type Placed<'a> = (
    &'a mut Vec<usize>,
    &'a mut Vec<Option<(usize, usize)>>,
    &'a mut Vec<(usize, usize)>,
);

impl Table {
    /// The table at the end of the rows `out`, the table of the logical lines `logicals` that start
    /// at the source lines `firsts`: the row of each source line, the start of each row, and the
    /// words of each source line at its row, counted in the source, so that they are the same at
    /// each width, where the table fits or not (DOC-17). The count of its lines.
    pub(super) fn put(
        self,
        out: &mut Vec<Row>,
        (rows, starts, words): Placed,
        logicals: &[Logical],
        firsts: &[usize],
    ) -> usize {
        let at = out.len();
        starts.resize(at, None);
        starts.extend(self.starts.iter().map(|s| s.map(|(k, ch)| (firsts[k], ch))));
        rows.extend(self.rows.iter().map(|row| at + row));
        words.extend(
            self.rows
                .iter()
                .zip(logicals)
                .map(|(row, l)| (at + row, count_words(&l.text))),
        );
        out.extend(self.lines);
        self.rows.len()
    }

    fn push(&mut self, row: Row, start: Option<(usize, usize)>) {
        self.lines.push(row);
        self.starts.push(start);
    }

    /// The source line `text`, the line `k` of the table, as it is: wrapped as the editor wraps it.
    fn raw(&mut self, text: &str, k: usize, width: usize) {
        self.rows[k] = self.lines.len();
        let starts = editor::wrap_line(text, width)
            .into_iter()
            .map(|(a, _)| Some((k, a)));
        self.lines.extend(raw_inked(text, width));
        self.starts.extend(starts);
    }

    /// The rows of the part `part` of the source lines `range` of the table `m`.
    fn part(
        &mut self,
        canvas: &super::table_draw::Canvas,
        m: &Model,
        range: Range<usize>,
        part: Part,
    ) {
        let start = Some((range.start, 0));
        let at = self.lines.len();
        match part {
            Part::Top => self.push(canvas.rule(None, Some(0)), start),
            // A head with no body ends at the bottom border under it.
            Part::Head if band_after(m, range.start).is_none() => {}
            Part::Head => self.push(
                canvas.rule(band_before(m, range.start), band_after(m, range.start)),
                start,
            ),
            Part::Bottom => self.push(canvas.rule(m.bands.checked_sub(1), None), start),
            Part::Gap if canvas.every_line => self.push(
                canvas.rule(band_before(m, range.start), band_after(m, range.start)),
                start,
            ),
            Part::Skip if canvas.every_line => self.push(Row::default(), start),
            Part::Band(b) => canvas
                .band(b)
                .into_iter()
                .enumerate()
                .for_each(|(i, row)| self.push(row, (i == 0).then_some((range.start, 0)))),
            Part::Caption => canvas
                .caption()
                .into_iter()
                .enumerate()
                .for_each(|(i, row)| self.push(row, (i == 0).then_some((range.start, 0)))),
            Part::Gap | Part::Skip => {}
        }
        // In a comment each line of a row starts a row of its own (FILES-121).
        if canvas.every_line && matches!(part, Part::Band(_)) {
            range
                .clone()
                .enumerate()
                .for_each(|(i, k)| self.rows[k] = (at + i).min(self.lines.len().saturating_sub(1)));
        }
    }
}

/// The row of cells over the line `k` of the table.
fn band_before(m: &Model, k: usize) -> Option<usize> {
    m.parts[..k].iter().rev().find_map(|p| {
        if let Part::Band(b) = p {
            Some(*b)
        } else {
            None
        }
    })
}

/// The row of cells under the line `k` of the table.
fn band_after(m: &Model, k: usize) -> Option<usize> {
    m.parts[k..].iter().find_map(|p| {
        if let Part::Band(b) = p {
            Some(*b)
        } else {
            None
        }
    })
}

/// The lines of the logical lines `logicals` from `i` that hold a table, as text.
pub(super) fn lines_of(logicals: &[Logical], range: Range<usize>) -> Vec<&str> {
    logicals[range].iter().map(|l| l.text.as_str()).collect()
}

/// The rows of the lines `text` of a cell with blocks at `width`: a note with no colors of code.
pub(super) fn block_rows(text: &[String], width: usize) -> Vec<Row> {
    let src: Vec<(String, Mark)> = text.iter().map(|l| (l.clone(), Mark::None)).collect();
    let at = split::Parse {
        front: false,
        colors: false,
        ..split::Parse::start(false)
    };
    logicals::render_logicals(
        &join(&src, false, false),
        &src,
        width,
        &at,
        (None, false),
        HashMap::new(),
    )
    .0
    .lines
}

#[cfg(test)]
#[path = "table_tests.rs"]
mod tests;
