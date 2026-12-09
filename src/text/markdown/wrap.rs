//! Wrapping styled text to a width. The wrap reads no style: it carries the style of each piece.
use super::*;

/// Word-wrap pieces of text, each with a style, to `width` columns: the pieces of each row. The
/// first row starts with `first`, the others with `rest`, in the default style. A token wider than
/// the rest of a row starts on the next row.
pub fn wrap_with<S: Copy + Default>(spans: Vec<(String, S)>, width: usize, first: &str, rest: &str) -> Vec<Vec<(String, S)>> {
    wrap_rule(spans, width, (first, rest), false)
}

/// `wrap_with`, but a token wider than a whole row starts on the row that it comes to and breaks
/// there, so that a row with little room for text shows a part of it (A7R-41).
pub fn wrap_filled<S: Copy + Default>(spans: Vec<(String, S)>, width: usize, first: &str, rest: &str) -> Vec<Vec<(String, S)>> {
    wrap_rule(spans, width, (first, rest), true)
}

/// The wrap of `wrap_with`; with `fill`, the wrap of `wrap_filled`.
fn wrap_rule<S: Copy + Default>(spans: Vec<(String, S)>, width: usize, (first, rest): (&str, &str), fill: bool) -> Vec<Vec<(String, S)>> {
    let mut lines: Vec<Vec<(String, S)>> = Vec::new();
    let mut cur: Vec<(String, S)> = vec![(first.to_string(), S::default())];
    let mut cur_w = first.width();
    // Break into (text, style) tokens at spaces, keeping trailing spaces; `None` is a `\n`.
    let tokens = spans.iter().flat_map(|(content, style)| {
        content.split('\n').enumerate().flat_map(move |(i, line)| {
            let pieces = line.split_inclusive(' ').map(move |p| Some((p.to_string(), *style)));
            (i > 0).then_some(None).into_iter().chain(pieces)
        })
    });
    for tok in tokens.collect::<Vec<_>>() {
        let Some((tok, style)) = tok else {
            lines.push(std::mem::take(&mut cur));
            cur.push((rest.to_string(), S::default()));
            cur_w = rest.width();
            continue;
        };
        let w = tok.trim_end().width();
        // With `fill`, a token wider than a whole row breaks anyway, so it starts on this row.
        let breaks = fill && w > width.saturating_sub(rest.width());
        if cur_w + w > width && cur_w > rest.width().max(first.width()) && !breaks {
            lines.push(std::mem::take(&mut cur));
            cur.push((rest.to_string(), S::default()));
            cur_w = rest.width();
        }
        if w > width.saturating_sub(cur_w) && w > 0 {
            // A single token longer than the line: hard-break it between grapheme clusters, by the
            // cells of each cluster: a ZWJ sequence and a flag pair stay whole (A7R-32).
            let mut piece = String::new();
            for cluster in unicode_segmentation::UnicodeSegmentation::graphemes(tok.as_str(), true) {
                let cw = cluster.width();
                if cur_w + cw > width {
                    cur.push((std::mem::take(&mut piece), style));
                    lines.push(std::mem::take(&mut cur));
                    cur.push((rest.to_string(), S::default()));
                    cur_w = rest.width();
                }
                piece.push_str(cluster);
                cur_w += cw;
            }
            cur.push((piece, style));
            continue;
        }
        cur_w += tok.width();
        cur.push((tok, style));
    }
    lines.push(cur);
    lines
}

/// Word-wrap pieces to `width` columns: the rows with no theme (MODEL-7).
pub fn wrap_rows(pieces: Vec<Piece>, width: usize, first: &str, rest: &str) -> Vec<Row> {
    wrap_with(pieces, width, first, rest).into_iter().map(Row::of).collect()
}

/// Cut pieces into rows of `width` cells, at any char.
pub(super) fn hard_wrap(pieces: Vec<Piece>, width: usize) -> Vec<Vec<Piece>> {
    let mut out: Vec<Vec<Piece>> = vec![vec![]];
    let mut w = 0;
    for (text, tone) in pieces {
        let mut buf = String::new();
        for ch in text.chars() {
            let cw = ch.width().unwrap_or(0);
            if w + cw > width {
                if !buf.is_empty() {
                    out.last_mut().expect("one row").push((std::mem::take(&mut buf), tone));
                }
                out.push(vec![]);
                w = 0;
            }
            buf.push(ch);
            w += cw;
        }
        if !buf.is_empty() {
            out.last_mut().expect("one row").push((buf, tone));
        }
    }
    out
}

/// The pieces padded with spaces to `width`, on the ink `fill`.
pub(super) fn pad(mut pieces: Vec<Piece>, width: usize, fill: Ink) -> Row {
    let used = width_of(&pieces);
    pieces.push(piece(" ".repeat(width.saturating_sub(used)), Ink::default()));
    Row::of(pieces).filled(fill)
}

#[cfg(test)]
#[path = "wrap_tests.rs"]
mod tests;
