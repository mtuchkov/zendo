//! The grid tables of pandoc (NOTE-47): borders of `+`, `-` and `|`, a head that ends with a line
//! of `=`, colons in that line or in the top line that align the columns (NOTE-48), and cells that
//! hold blocks and span columns or rows, as in pandoc 3.
use super::table_find::{Cell, Model, Part, Source, colons, screen};
use std::cell;
use std::collections::{BTreeSet, HashMap};
use std::ops::Range;

/// The cells of the screen of the lines of a grid table, each padded to the widest: pandoc counts
/// the columns of a grid by the cells of the screen.
struct Chars(Vec<Vec<String>>);

impl Chars {
    /// The char at the cell `x` of the line `y`: a space for the second cell of a wide char.
    fn at(&self, y: usize, x: usize) -> char {
        self.0
            .get(y)
            .and_then(|l| l.get(x))
            .and_then(|c| c.chars().next())
            .unwrap_or(' ')
    }

    /// Whether the char at `x` of the line `y` is a corner: a `+` with a border at its side.
    fn corner(&self, y: usize, x: usize) -> bool {
        let side = |c: char| matches!(c, '-' | '=' | ':');
        self.at(y, x) == '+' && (side(self.at(y, x + 1)) || (x > 0 && side(self.at(y, x - 1))))
    }

    /// The text of the lines `ys` between the chars `xs`, with no blank lines at its ends and no
    /// indent that all its lines share.
    fn text(&self, ys: Range<usize>, xs: Range<usize>) -> Vec<String> {
        let cells = |y: usize| {
            self.0
                .get(y)
                .map(|l| l[xs.start.min(l.len())..xs.end.min(l.len())].concat())
                .unwrap_or_default()
        };
        let lines: Vec<String> = ys.map(|y| cells(y).trim_end().to_string()).collect();
        let (a, b) = (
            lines.iter().position(|l| !l.is_empty()),
            lines.iter().rposition(|l| !l.is_empty()),
        );
        let Some((a, b)) = a.zip(b) else {
            return Vec::new();
        };
        let indent = lines[a..=b]
            .iter()
            .filter(|l| !l.is_empty())
            .map(|l| l.chars().take_while(|c| *c == ' ').count())
            .min()
            .unwrap_or(0);
        lines[a..=b]
            .iter()
            .map(|l| l.chars().skip(indent).collect())
            .collect()
    }
}

thread_local! {
    /// The grids that the reads of this thread parsed past their top border: a test counts the work.
    static GRIDS: cell::Cell<usize> = const { cell::Cell::new(0) };
}

/// The grids that the reads of this thread parsed so far (BUDGET-1).
#[cfg(test)]
pub(super) fn grids() -> usize {
    GRIDS.get()
}

/// Whether the line is a whole border of a grid table: `+`, `-`, `=` and `:`, from `+` to `+`.
fn border(line: &str) -> bool {
    let t = line.trim();
    t.len() >= 3
        && t.starts_with('+')
        && t.ends_with('+')
        && t.contains(['-', '='])
        && t.chars().all(|c| matches!(c, '+' | '-' | '=' | ':'))
}

/// A grid table at the line `i`: from its top border to its last whole border. Err: the lines of
/// the run of borders and rows from the line `i` when they hold no grid, where the read starts no
/// other grid (BUDGET-1).
pub(super) fn grid<S: Source + ?Sized>(src: &S, i: usize) -> Result<Model, usize> {
    let Some(top) = src.line(i).filter(|l| border(l)) else {
        return Err(0);
    };
    GRIDS.set(GRIDS.get() + 1);
    let run = (i..)
        .take_while(|&k| {
            src.line(k)
                .is_some_and(|l| l.trim_start().starts_with(['+', '|']))
        })
        .count();
    parse(src, i, top, run).ok_or(run)
}

/// The grid of the lines of the run of `run` lines from the line `i`, whose first line is `top`.
fn parse<S: Source + ?Sized>(src: &S, i: usize, top: &str, run: usize) -> Option<Model> {
    let indent = top.chars().take_while(|c| c.is_whitespace()).count();
    let n = (0..run)
        .rev()
        .find(|&k| src.line(i + k).is_some_and(border))?
        + 1;
    let mut lines: Vec<Vec<String>> = (i..i + n)
        .map(|k| {
            screen(src.line(k).unwrap_or(""))
                .into_iter()
                .skip(indent)
                .collect()
        })
        .collect();
    let width = lines.iter().map(Vec::len).max().unwrap_or(0);
    lines
        .iter_mut()
        .for_each(|l| l.resize(width, " ".to_string()));
    let g = &Chars(lines);
    let rows: Vec<usize> = (0..n)
        .filter(|&y| (0..width).any(|x| g.corner(y, x)))
        .collect();
    let cols: Vec<usize> = rows
        .iter()
        .flat_map(|&y| (0..width).filter(move |&x| g.corner(y, x)))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let edge = top.trim().chars().count() - 1;
    let ok = n >= 3
        && rows.first() == Some(&0)
        && rows.last() == Some(&(n - 1))
        && cols.first() == Some(&0)
        && cols.last() == Some(&edge)
        && rows.windows(2).all(|w| w[1] > w[0] + 1);
    if !ok {
        return None;
    }
    let cells = cells(g, &rows, &cols)?;
    Some(model(g, &rows, &cols, cells))
}

/// The cells of the grid `g` with the row borders `rows` and the column borders `cols`: the units
/// between two borders that no border splits are one cell, which must be a rectangle.
fn cells(g: &Chars, rows: &[usize], cols: &[usize]) -> Option<Vec<Cell>> {
    let (nr, nc) = (rows.len() - 1, cols.len() - 1);
    let mut root: Vec<usize> = (0..nr * nc).collect();
    fn find(root: &mut [usize], u: usize) -> usize {
        let mut u = u;
        while root[u] != u {
            root[u] = root[root[u]];
            u = root[u];
        }
        u
    }
    let mut join = |a: usize, b: usize| {
        let (ra, rb) = (find(&mut root, a), find(&mut root, b));
        root[ra.max(rb)] = ra.min(rb);
    };
    for (r, c) in (0..nr).flat_map(|r| (0..nc).map(move |c| (r, c))) {
        if c + 1 < nc && g.at(rows[r] + 1, cols[c + 1]) != '|' {
            join(r * nc + c, r * nc + c + 1);
        }
        if r + 1 < nr && !matches!(g.at(rows[r + 1], cols[c] + 1), '-' | '=' | ':') {
            join(r * nc + c, (r + 1) * nc + c);
        }
    }
    let mut boxes: HashMap<usize, (usize, usize, usize, usize, usize)> = HashMap::new();
    for u in 0..nr * nc {
        let (r, c) = (u / nc, u % nc);
        let b = boxes.entry(find(&mut root, u)).or_insert((r, c, r, c, 0));
        *b = (b.0.min(r), b.1.min(c), b.2.max(r), b.3.max(c), b.4 + 1);
    }
    let mut out: Vec<Cell> = Vec::new();
    for (r0, c0, r1, c1, units) in boxes.into_values() {
        if units != (r1 - r0 + 1) * (c1 - c0 + 1) {
            return None;
        }
        let text = g.text(rows[r0] + 1..rows[r1 + 1], cols[c0] + 1..cols[c1 + 1]);
        let blocks = text
            .iter()
            .any(|l| l.is_empty() || super::starts_block(l.trim_start()));
        let text = if blocks {
            text
        } else {
            vec![text.iter().map(|l| l.trim()).collect::<Vec<_>>().join(" ")]
        };
        out.push(Cell {
            text,
            blocks,
            row: r0,
            rows: r1 - r0 + 1,
            col: c0,
            cols: c1 - c0 + 1,
        });
    }
    out.sort_by_key(|c| (c.row, c.col));
    Some(out)
}

/// The model of the grid `g` with its cells: the head ends at the first inner border of `=`, and
/// the colons of that border, or of the top one, align the columns.
fn model(g: &Chars, rows: &[usize], cols: &[usize], cells: Vec<Cell>) -> Model {
    let n = rows[rows.len() - 1] + 1;
    let head = rows[1..rows.len() - 1]
        .iter()
        .position(|&y| g.0[y].iter().any(|c| c == "="));
    let marks = head.map_or(0, |h| rows[h + 1]);
    let align = cols
        .windows(2)
        .map(|w| colons(g.at(marks, w[0] + 1) == ':', g.at(marks, w[1] - 1) == ':'))
        .collect();
    let band = |y: usize| rows.partition_point(|&r| r < y) - 1;
    let parts = (0..n)
        .map(|y| match y {
            0 => Part::Top,
            y if y == n - 1 => Part::Bottom,
            y if head.is_some_and(|h| rows[h + 1] == y) => Part::Head,
            y if rows.binary_search(&y).is_ok() => Part::Gap,
            y => Part::Band(band(y)),
        })
        .collect();
    Model {
        cols: cols.len() - 1,
        align,
        head: head.map_or(0, |h| h + 1),
        bands: rows.len() - 1,
        cells,
        parts,
        caption: None,
    }
}
