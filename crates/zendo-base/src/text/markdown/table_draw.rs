//! The drawing of a table: the widths of its columns that fit the pane, its cells wrapped in them,
//! its borders with the joints where cells span columns or rows, and its stripes (NOTE-2, NOTE-34,
//! NOTE-46).
use super::table::block_rows;
use super::table_find::{Cell, Model, Part};
use super::{
    Hue, Ink, Piece, Row, UnicodeWidthStr, hard_wrap, inline, piece, width_of, wrap_rows, wrap_with,
};
use std::iter;

/// A table laid out at a width: the widths of its columns, the rows of each cell, the height of
/// each of its rows, and the cell at each row and column.
pub(super) struct Canvas<'a> {
    m: &'a Model,
    w: Vec<usize>,
    laid: Vec<Vec<Vec<Piece>>>,
    h: Vec<usize>,
    owner: Vec<Vec<usize>>,
    width: usize,
    /// Each source line gets a row at least, and a line between two rows is a border (FILES-121).
    pub(super) every_line: bool,
}

impl<'a> Canvas<'a> {
    /// The layout of `m` at `width`; none when it does not fit even with narrow columns.
    pub(super) fn new(m: &'a Model, width: usize, every_line: bool) -> Option<Canvas<'a>> {
        let mut owner = vec![vec![usize::MAX; m.cols]; m.bands];
        let units = m.cells.iter().enumerate().flat_map(|(k, c)| {
            (c.row..c.row + c.rows)
                .flat_map(move |r| (c.col..c.col + c.cols).map(move |x| (k, r, x)))
        });
        for (k, r, x) in units {
            *owner.get_mut(r)?.get_mut(x)? = k;
        }
        if m.cols == 0 || m.bands == 0 || owner.iter().flatten().any(|o| *o == usize::MAX) {
            return None;
        }
        let w = fit_columns(naturals(m), width)?;
        let laid: Vec<Vec<Vec<Piece>>> = m
            .cells
            .iter()
            .map(|c| lay(m, c, span_width(&w, c)))
            .collect();
        let h = heights(m, &laid, every_line);
        Some(Canvas {
            m,
            w,
            laid,
            h,
            owner,
            width,
            every_line,
        })
    }

    /// The border between the row `above` and the row `below`: the top with none above, the bottom
    /// with none below. A cell that goes on across it has no line there.
    pub(super) fn rule(&self, above: Option<usize>, below: Option<usize>) -> Row {
        let cols = self.m.cols;
        let line = |c: usize| match (above, below) {
            (Some(a), Some(b)) => self.owner[a][c] != self.owner[b][c],
            _ => true,
        };
        let vertical = |band: Option<usize>, j: usize| {
            band.is_some_and(|r| j == 0 || j == cols || self.owner[r][j - 1] != self.owner[r][j])
        };
        let text: String = (0..=cols)
            .flat_map(|j| {
                let joint = joint(
                    vertical(above, j),
                    vertical(below, j),
                    j > 0 && line(j - 1),
                    j < cols && line(j),
                );
                let seg = (j < cols).then(|| if line(j) { "─" } else { " " }.repeat(self.w[j] + 2));
                iter::once(joint.to_string()).chain(seg)
            })
            .collect();
        Row::of(vec![piece(text, Ink::of(Hue::Dim))])
    }

    /// The rendered rows of the row of cells `b`.
    pub(super) fn band(&self, b: usize) -> Vec<Row> {
        (0..self.h[b]).map(|k| self.band_line(b, k)).collect()
    }

    /// The rendered row `k` of the row of cells `b`: each cell with the bar at its left, and the bar
    /// at the right of the last one, in the stripe of their cell.
    fn band_line(&self, b: usize, k: usize) -> Row {
        let border = Ink::of(Hue::Dim);
        let cells: Vec<usize> = self.owner[b]
            .chunk_by(|x, y| x == y)
            .map(|g| g[0])
            .collect();
        let mut out: Vec<Piece> = cells
            .iter()
            .flat_map(|&idx| {
                let c = &self.m.cells[idx];
                let line = self.h[c.row..b].iter().sum::<usize>() + k;
                let text = self.laid[idx].get(line).cloned().unwrap_or_default();
                let seg = iter::once(piece("│", border))
                    .chain(align_cell(
                        text,
                        span_width(&self.w, c),
                        self.m.align.get(c.col).copied(),
                    ))
                    .collect();
                striped(seg, self.stripe(c))
            })
            .collect();
        let last = cells
            .last()
            .is_some_and(|&idx| self.stripe(&self.m.cells[idx]));
        out.extend(striped(vec![piece("│", border)], last));
        Row::of(out)
    }

    /// The second body row and each other one after it get the stripe background (NOTE-34); a cell
    /// that spans rows keeps the stripe of its first row.
    fn stripe(&self, c: &Cell) -> bool {
        c.row >= self.m.head && (c.row - self.m.head + 1).is_multiple_of(2)
    }

    /// The caption wrapped to the width, in the dim color (NOTE-49).
    pub(super) fn caption(&self) -> Vec<Row> {
        self.m
            .caption
            .as_ref()
            .map(|c| wrap_rows(inline(c, Ink::of(Hue::Dim)), self.width, "", ""))
            .unwrap_or_default()
    }
}

/// The box char with arms up, down, left and right.
fn joint(up: bool, down: bool, left: bool, right: bool) -> char {
    match (up, down, left, right) {
        (false, true, false, true) => '┌',
        (false, true, true, false) => '┐',
        (false, true, true, true) => '┬',
        (true, false, false, true) => '└',
        (true, false, true, false) => '┘',
        (true, false, true, true) => '┴',
        (true, true, false, true) => '├',
        (true, true, true, false) => '┤',
        (true, true, true, true) => '┼',
        (false, false, false, false) => ' ',
        (_, _, false, false) => '│',
        _ => '─',
    }
}

/// The ink of the text of a cell: bold in the head.
fn ink(m: &Model, c: &Cell) -> Ink {
    let base = Ink::of(Hue::Fg);
    if c.row < m.head { base.bold() } else { base }
}

/// The width of the columns of the cell `c` with the borders between them.
fn span_width(w: &[usize], c: &Cell) -> usize {
    w[c.col..c.col + c.cols].iter().sum::<usize>() + 3 * (c.cols - 1)
}

/// The width that the cell `c` takes on one row: its text, or its widest line of blocks.
fn natural(m: &Model, c: &Cell) -> usize {
    if c.blocks {
        c.text.iter().map(|l| l.width()).max().unwrap_or(0) + 2
    } else {
        width_of(&inline(&c.text.join(" "), ink(m, c)))
    }
}

/// The natural width of each column: of its cells, and a cell that spans columns widens the last
/// of them when it needs more.
fn naturals(m: &Model) -> Vec<usize> {
    let mut w = vec![1; m.cols];
    m.cells
        .iter()
        .filter(|c| c.cols == 1)
        .for_each(|c| w[c.col] = w[c.col].max(natural(m, c)));
    for c in m.cells.iter().filter(|c| c.cols > 1) {
        let (have, need) = (span_width(&w, c), natural(m, c));
        w[c.col + c.cols - 1] += need.saturating_sub(have);
    }
    w
}

/// The rows of the cell `c` at `width`: its paragraph wrapped, or its blocks rendered as a note;
/// no row is wider than the cell.
fn lay(m: &Model, c: &Cell, width: usize) -> Vec<Vec<Piece>> {
    if c.blocks {
        let fill = |row: &Row| -> Vec<Piece> {
            let mut pieces = row.pieces();
            pieces
                .iter_mut()
                .filter(|p| p.1.ink.bg == Hue::None)
                .for_each(|p| p.1.ink.bg = row.fill.bg);
            pieces
        };
        return block_rows(&c.text, width)
            .iter()
            .map(fill)
            .flat_map(|r| fit(r, width))
            .collect();
    }
    wrap_with(inline(&c.text.join(" "), ink(m, c)), width, "", "")
        .into_iter()
        .map(trim_cell)
        .flat_map(|r| fit(r, width))
        .collect()
}

/// The row `r` of a cell, cut into rows of `width` when it is wider: no text of the cell is lost.
fn fit(r: Vec<Piece>, width: usize) -> Vec<Vec<Piece>> {
    if width_of(&r) > width {
        hard_wrap(r, width)
    } else {
        vec![r]
    }
}

/// The height of each row of cells: its highest cell, a cell that spans rows adds what it needs
/// more to the last of them; with `every_line`, a row has a line for each of its source lines.
fn heights(m: &Model, laid: &[Vec<Vec<Piece>>], every_line: bool) -> Vec<usize> {
    let mut h = vec![0; m.bands];
    if every_line {
        m.parts
            .iter()
            .filter_map(|p| {
                if let Part::Band(b) = p {
                    Some(*b)
                } else {
                    None
                }
            })
            .for_each(|b| h[b] += 1);
    }
    h.iter_mut().for_each(|n| *n = (*n).max(1));
    m.cells
        .iter()
        .zip(laid)
        .filter(|(c, _)| c.rows == 1)
        .for_each(|(c, l)| h[c.row] = h[c.row].max(l.len()));
    for (c, l) in m.cells.iter().zip(laid).filter(|(c, _)| c.rows > 1) {
        let have: usize = h[c.row..c.row + c.rows].iter().sum();
        h[c.row + c.rows - 1] += l.len().saturating_sub(have);
    }
    h
}

/// Source row `r` of a table is striped: its pieces get the stripe background (NOTE-34). A piece
/// with its own background, such as inline code, keeps it.
fn striped(mut pieces: Vec<Piece>, on: bool) -> Vec<Piece> {
    if on {
        pieces
            .iter_mut()
            .filter(|p| p.1.ink.bg == Hue::None)
            .for_each(|p| p.1.ink.bg = Hue::Stripe);
    }
    pieces
}

/// Column widths that fit the width: the widest column gives up a char at a time, down to 3.
fn fit_columns(natural: Vec<usize>, width: usize) -> Option<Vec<usize>> {
    let cols = natural.len();
    let frame = cols + 1 + 2 * cols;
    if width < frame + 3 * cols {
        return None;
    }
    let mut w = natural;
    while w.iter().sum::<usize>() + frame > width {
        let (k, _) = w
            .iter()
            .enumerate()
            .max_by_key(|(_, v)| **v)
            .expect("columns");
        if w[k] <= 3 {
            break;
        }
        w[k] -= 1;
    }
    Some(w)
}

/// A wrapped row of a cell without the spaces at its ends: they would make it wider than its column.
fn trim_cell(mut cell: Vec<Piece>) -> Vec<Piece> {
    // A wrapped row can end in a space.
    while let Some(last) = cell.last_mut() {
        let t = last.0.trim_end().to_string();
        if t.is_empty() {
            cell.pop();
            continue;
        }
        last.0 = t;
        break;
    }
    // And a wrapped row can start with the pad space of inline code.
    while let Some(first) = cell.first_mut() {
        let t = first.0.trim_start().to_string();
        if t.is_empty() {
            cell.remove(0);
            continue;
        }
        first.0 = t;
        break;
    }
    cell
}

/// The cell padded to its column, aligned left, right or center.
fn align_cell(cell: Vec<Piece>, width: usize, align: Option<char>) -> Vec<Piece> {
    let gap = width.saturating_sub(width_of(&cell));
    let (before, after) = match align {
        Some('r') => (gap, 0),
        Some('c') => (gap / 2, gap - gap / 2),
        _ => (0, gap),
    };
    let mut out = vec![piece(" ".repeat(1 + before), Ink::default())];
    out.extend(cell);
    out.push(piece(" ".repeat(after + 1), Ink::default()));
    out
}
