//! The simple and the multiline tables of pandoc (NOTE-47): rows of dashes mark the columns; the
//! place of the head over its dashes aligns each column (NOTE-48). A row of dashes with one group
//! is no table (NOTE-50).
use super::fence::is_fence;
use super::table_find::{Cell, Model, Part, Source, screen};
use std::iter;
use unicode_width::UnicodeWidthStr;

/// The groups of dashes of a line of dashes and spaces: the char where each starts and where it
/// ends. None for another line, and for a line of single dashes, as `- - -`, which is a rule.
pub(super) fn groups(line: &str) -> Option<Vec<(usize, usize)>> {
    let t = line.trim_end();
    if !t.contains('-') || !t.chars().all(|c| c == '-' || c == ' ') {
        return None;
    }
    let chars: Vec<char> = t.chars().collect();
    let starts = (0..chars.len()).filter(|&k| chars[k] == '-' && (k == 0 || chars[k - 1] == ' '));
    let out: Vec<(usize, usize)> = starts
        .map(|s| {
            (
                s,
                (s..chars.len())
                    .find(|&k| chars[k] == ' ')
                    .unwrap_or(chars.len()),
            )
        })
        .collect();
    out.iter().any(|(a, b)| b - a >= 2).then_some(out)
}

/// The groups of a row of dashes with two groups or more: the columns of a table (NOTE-50).
pub(super) fn columns(line: Option<&str>) -> Option<Vec<(usize, usize)>> {
    line.and_then(groups).filter(|g| g.len() >= 2)
}

/// A row of dashes with one group of three or more: the top of a multiline table, or a rule.
pub(super) fn rule(line: Option<&str>) -> bool {
    line.and_then(groups)
        .is_some_and(|g| g.len() == 1 && g[0].1 - g[0].0 >= 3)
}

fn blank(line: &str) -> bool {
    line.trim().is_empty()
}

/// The end of a run of lines that a multiline table cannot hold: the end of the text, two blank
/// lines or a code fence.
fn stops<S: Source + ?Sized>(src: &S, k: usize) -> bool {
    match src.line(k) {
        None => true,
        Some(l) => is_fence(l) || (blank(l) && src.line(k + 1).is_none_or(blank)),
    }
}

/// Whether the line `k` is a row of dashes that closes a table: a blank line or the end comes after
/// it, as pandoc reads it, or a heading or an item, where a block starts (DOC-15): the table reads
/// in a block as in the whole text.
fn closes<S: Source + ?Sized>(src: &S, k: usize) -> bool {
    let alone = |l: &str| {
        super::heading(l.trim_start()).is_some() || super::bullet(l.trim_start()).is_some()
    };
    src.line(k).and_then(groups).is_some() && src.line(k + 1).is_none_or(|l| blank(l) || alone(l))
}

/// The lines from its top that the closing row of a multiline or a headless table can be at, at
/// most (NOTE-45): the read of a row of dashes that closes no table stops there (BUDGET-1).
const REACH: usize = 256;

/// The highest place above the line `line` where a read of the lines starts a table that holds
/// the line, or where a multiline table that can hold it starts: a row of dashes of two groups or
/// more, or the top rule over the head over such a row or over the line; with no code fence and no
/// two blank lines between. A change of a line below it can make the table or take it away
/// (DOC-15, DOC-16).
pub(super) fn opener_above<S: Source + ?Sized>(src: &S, line: usize) -> Option<usize> {
    let line_at = |k: usize| src.line(k).unwrap_or("");
    let stop =
        |k: usize| is_fence(line_at(k)) || (blank(line_at(k)) && k > 0 && blank(line_at(k - 1)));
    // The closing row and the line after it, which closes it, are at most `REACH + 1` lines below.
    let above: Vec<usize> = (line.saturating_sub(REACH + 1)..line)
        .rev()
        .take_while(|&k| !stop(k))
        .collect();
    let head = |k: usize| {
        (0..k)
            .rev()
            .take_while(|&h| !no_head(line_at(h)))
            .last()
            .filter(|&h| h > 0 && rule(src.line(h - 1)))
            .map(|h| h - 1)
    };
    // A top rule over head lines down to the line: the line can be the row of dashes under them.
    let heads = |k: usize| rule(src.line(k)) && (k + 1..line).all(|h| !no_head(line_at(h)));
    let tops: Vec<usize> = above
        .iter()
        .flat_map(|&k| {
            [
                columns(src.line(k)).map(|_| k),
                columns(src.line(k)).and_then(|_| head(k)),
                heads(k).then_some(k),
            ]
        })
        .flatten()
        .collect();
    // No row of dashes or top rule near: no multiline table holds the line, and the read stops.
    let from = tops
        .iter()
        .chain(above.last())
        .copied()
        .min()
        .filter(|_| !tops.is_empty())?;
    // The places where a read of the lines from there starts a table or a line, as the blocks read
    // them: a top in a table that starts over it is no top.
    let mut finder = super::table_find::Finder::default();
    let reads = iter::successors(Some(from), |&i| {
        (i < line).then(|| i + finder.find(src, i, false).map_or(1, |m| m.parts.len()))
    });
    let found =
        |i: usize| super::table_find::find(src, i, false).map(|m| i + m.parts.len() >= line);
    reads
        .take_while(|&i| i < line)
        .find(|&i| found(i).unwrap_or_else(|| tops.contains(&i)))
}

/// A line that cannot be the head of a table: a blank line, a row of dashes, a code fence or a
/// heading, which pandoc reads before a table.
fn no_head(line: &str) -> bool {
    blank(line)
        || groups(line).is_some()
        || is_fence(line)
        || super::heading(line.trim_start()).is_some()
}

/// The source lines of each row of a table, and its closing row of dashes.
type Body = (Vec<Vec<usize>>, Option<usize>);

/// The body of a table with its top at the line `top` from the line `from` to its closing row of
/// dashes. `simple`: each line is a row and a blank line ends the table, which needs no closing
/// row. Err: the line where the run stops with no closing row, at most `REACH` lines from the top.
fn rows<S: Source + ?Sized>(
    src: &S,
    (top, from): (usize, usize),
    simple: bool,
) -> Result<Body, usize> {
    let mut out: Vec<Vec<usize>> = Vec::new();
    let mut k = from;
    let mut open = false;
    loop {
        let line = src.line(k);
        if simple && line.is_none_or(|l| blank(l) || is_fence(l)) {
            return Ok((out, None));
        }
        if !simple && k > top + REACH {
            return Err(k);
        }
        if closes(src, k) {
            return Ok((out, Some(k)));
        }
        if !simple && (stops(src, k) || line.and_then(groups).is_some()) {
            return Err(k);
        }
        let l = line.expect("a line before the stop");
        match (blank(l), open && !simple) {
            (true, _) => open = false,
            (false, true) => out.last_mut().expect("an open row").push(k),
            (false, false) => {
                out.push(vec![k]);
                open = true;
            }
        }
        k += 1;
    }
}

/// A simple or a multiline table at the line `i`.
pub(super) fn dashed<S: Source + ?Sized>(src: &S, i: usize) -> Option<Model> {
    if rule(src.line(i)) {
        return multiline_head(src, i);
    }
    if let Some(cols) = columns(src.line(i)) {
        return headless(src, i, &cols);
    }
    src.line(i).filter(|l| !no_head(l))?;
    let cols = columns(src.line(i + 1))?;
    let (body, close) = rows(src, (i, i + 2), true).ok()?;
    Some(build(src, (vec![i], body), &cols, (Some(i + 1), close), i))
}

/// A multiline table with a head at the line `i`, its top row of dashes.
fn multiline_head<S: Source + ?Sized>(src: &S, i: usize) -> Option<Model> {
    let g = (i + 1..).find(|&k| src.line(k).is_none_or(no_head))?;
    let cols = columns(src.line(g)).filter(|_| g > i + 1)?;
    let (body, close) = rows(src, (i, g + 1), false).ok()?;
    let close = close?;
    Some(build(
        src,
        ((i + 1..g).collect(), body),
        &cols,
        (Some(g), Some(close)),
        i,
    ))
}

/// A table with no head at the line `i`, its top row of dashes `cols`: simple when no blank line
/// comes before its closing row, else multiline.
fn headless<S: Source + ?Sized>(src: &S, i: usize, cols: &[(usize, usize)]) -> Option<Model> {
    let (body, close) = rows(src, (i, i + 1), false).ok()?;
    let close = close?;
    let simple = body.iter().map(Vec::len).sum::<usize>() == close - i - 1;
    let body = if simple {
        (i + 1..close).map(|k| vec![k]).collect()
    } else {
        body
    };
    (!body.is_empty()).then(|| build(src, (Vec::new(), body), cols, (None, Some(close)), i))
}

/// The model of a table at the line `top` with the head lines `head`, the rows `body`, the
/// columns `cols`, the row of dashes under the head and the closing one.
fn build<S: Source + ?Sized>(
    src: &S,
    (head, body): (Vec<usize>, Vec<Vec<usize>>),
    cols: &[(usize, usize)],
    (under, close): (Option<usize>, Option<usize>),
    top: usize,
) -> Model {
    let line = |k: usize| src.line(k).unwrap_or("");
    let bands: Vec<Vec<usize>> = (!head.is_empty())
        .then_some(head.clone())
        .into_iter()
        .chain(body)
        .collect();
    let first = bands.first().cloned().unwrap_or_default();
    let align = cols
        .iter()
        .enumerate()
        .map(|(c, g)| {
            align(
                &first
                    .iter()
                    .map(|&k| span(line(k), cols, c, true))
                    .collect::<Vec<_>>(),
                g.1 - g.0,
            )
        })
        .collect();
    let cells = bands
        .iter()
        .enumerate()
        .flat_map(|(r, lines)| (0..cols.len()).map(move |c| (r, c, lines)))
        .map(|(r, c, lines)| {
            let words: Vec<String> = lines
                .iter()
                .map(|&k| span(line(k), cols, c, false).trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            Cell::one(words.join(" "), r, c)
        });
    let end = [close, under, bands.last().and_then(|b| b.last().copied())]
        .into_iter()
        .flatten()
        .max()
        .unwrap_or(top)
        + 1;
    let mut parts = vec![Part::Gap; end - top];
    let mut put = |k: usize, p: Part| parts[k - top] = p;
    bands
        .iter()
        .enumerate()
        .for_each(|(r, lines)| lines.iter().for_each(|&k| put(k, Part::Band(r))));
    if head.is_empty() || head[0] > top {
        put(top, Part::Top);
    }
    under.iter().for_each(|&k| put(k, Part::Head));
    close.iter().for_each(|&k| put(k, Part::Bottom));
    Model {
        cols: cols.len(),
        align,
        head: usize::from(!head.is_empty()),
        bands: bands.len(),
        cells: cells.collect(),
        parts,
        caption: None,
    }
}

/// The text of the column `c` of the line `line`, by the cells of the screen, as pandoc counts
/// them: from the start of its dashes to the start of the dashes of the next column; with `dashes`
/// off, the first column from the start of the line.
fn span(line: &str, cols: &[(usize, usize)], c: usize, dashes: bool) -> String {
    let from = if c == 0 && !dashes { 0 } else { cols[c].0 };
    let to = cols.get(c + 1).map_or(usize::MAX, |g| g.0);
    screen(line)
        .into_iter()
        .skip(from)
        .take(to - from)
        .collect()
}

/// The alignment of a column as pandoc reads it from the head over its dashes of `len` cells: the
/// shortest line of the head, flush with the dashes at the left only aligns left, at the right only
/// right, at neither center (NOTE-48).
fn align(head: &[String], len: usize) -> char {
    let lines: Vec<&str> = head
        .iter()
        .map(|s| s.trim_end())
        .filter(|s| !s.is_empty())
        .collect();
    let Some(short) = lines.iter().min_by_key(|s| s.width()) else {
        return 'l';
    };
    match (short.starts_with(' '), short.width() < len) {
        (true, false) => 'r',
        (true, true) => 'c',
        _ => 'l',
    }
}
