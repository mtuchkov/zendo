//! Wrapping styled text to a width. The wrap reads no style: it carries the style of each piece.
use super::*;

/// Word-wrap pieces of text, each with a style, to `width` columns: the pieces of each row. The
/// first row starts with `first`, the others with `rest`, in the default style. A token wider than
/// the rest of a row starts on the next row.
pub fn wrap_with<S: Copy + Default>(spans: Vec<(String, S)>, width: usize, first: &str, rest: &str) -> Vec<Vec<(String, S)>> {
    wrap_rule(spans, width, (first, rest), false)
}

/// `wrap_with` that breaks as type does (UAX #14): a token that does not fit the rest of a row
/// breaks between two wide clusters, as two ideographs are, at the cluster that no longer fits, so
/// that Chinese or Japanese text after a name starts on its row; a token wider than a whole row
/// starts on the row that it comes to (A7R-41). A word that fits a row moves whole.
pub fn wrap_filled<S: Copy + Default>(spans: Vec<(String, S)>, width: usize, first: &str, rest: &str) -> Vec<Vec<(String, S)>> {
    wrap_rule(spans, width, (first, rest), true)
}

/// The rows that a wrap makes: the rows that are done, the row that it fills and its cells.
struct Rows<'a, S> {
    lines: Vec<Vec<(String, S)>>,
    cur: Vec<(String, S)>,
    cur_w: usize,
    rest: &'a str,
}

impl<S: Copy + Default> Rows<'_, S> {
    /// The row is done; the next one starts with `rest`.
    fn next_row(&mut self) {
        self.lines.push(std::mem::take(&mut self.cur));
        self.cur.push((self.rest.to_string(), S::default()));
        self.cur_w = self.rest.width();
    }

    /// `text` goes on the row.
    fn push(&mut self, text: String, style: S) {
        self.cur_w += text.width();
        self.cur.push((text, style));
    }

    /// A token longer than the row: hard-broken between grapheme clusters, by the cells of each
    /// cluster: a ZWJ sequence and a flag pair stay whole (A7R-32).
    fn hard_break(&mut self, tok: &str, style: S, width: usize) {
        let mut piece = String::new();
        for cluster in unicode_segmentation::UnicodeSegmentation::graphemes(tok, true) {
            let cw = cluster.width();
            if self.cur_w + cw > width {
                self.cur.push((std::mem::take(&mut piece), style));
                self.next_row();
            }
            piece.push_str(cluster);
            self.cur_w += cw;
        }
        self.cur.push((piece, style));
    }
}

/// The byte where `tok` breaks so that its first part fits `room` cells: the last break between
/// two wide clusters, as between two ideographs, that leaves at most `room` cells before it.
fn wide_cut(tok: &str, room: usize) -> Option<usize> {
    let clusters: Vec<(usize, &str)> = unicode_segmentation::UnicodeSegmentation::grapheme_indices(tok, true).collect();
    let mut used = 0;
    let fits = clusters.windows(2).take_while(|pair| {
        used += pair[0].1.width();
        used <= room
    });
    fits.filter(|pair| pair[0].1.width() == 2 && pair[1].1.width() == 2).map(|pair| pair[1].0).last()
}

/// The wrap of `wrap_with`; with `fill`, the wrap of `wrap_filled`.
fn wrap_rule<S: Copy + Default>(spans: Vec<(String, S)>, width: usize, (first, rest): (&str, &str), fill: bool) -> Vec<Vec<(String, S)>> {
    let mut rows = Rows { lines: Vec::new(), cur: vec![(first.to_string(), S::default())], cur_w: first.width(), rest };
    // Break into (text, style) tokens at spaces, keeping trailing spaces; `None` is a `\n`.
    let tokens = spans.iter().flat_map(|(content, style)| {
        content.split('\n').enumerate().flat_map(move |(i, line)| {
            let pieces = line.split_inclusive(' ').map(move |p| Some((p.to_string(), *style)));
            (i > 0).then_some(None).into_iter().chain(pieces)
        })
    });
    for tok in tokens.collect::<Vec<_>>() {
        let Some((mut tok, style)) = tok else {
            rows.next_row();
            continue;
        };
        // With `fill`, a token wider than a whole row breaks anyway, so it starts on this row.
        let whole = fill && tok.trim_end().width() > width.saturating_sub(rest.width());
        let fits = rows.cur_w + tok.trim_end().width() <= width;
        if let Some(at) = (fill && !whole && !fits).then(|| wide_cut(&tok, width.saturating_sub(rows.cur_w))).flatten() {
            let tail = tok.split_off(at);
            rows.push(tok, style);
            rows.next_row();
            tok = tail;
        }
        let w = tok.trim_end().width();
        if rows.cur_w + w > width && rows.cur_w > rest.width().max(first.width()) && !whole {
            rows.next_row();
        }
        if w > width.saturating_sub(rows.cur_w) && w > 0 {
            rows.hard_break(&tok, style, width);
        } else {
            rows.push(tok, style);
        }
    }
    rows.lines.push(rows.cur);
    rows.lines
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
