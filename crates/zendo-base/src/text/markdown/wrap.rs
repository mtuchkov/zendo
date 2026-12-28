//! Wrapping styled text to a width. The wrap reads no style: it carries the style of each piece,
//! and it tells how each row that it broke continues the row above it (PANES-70).
use super::{Ink, Piece, Row, UnicodeWidthChar, UnicodeWidthStr, piece, width_of};
use crate::text::rejoin::Cont;
use std::mem;

/// Word-wrap pieces of text, each with a style, to `width` columns: the pieces of each row. The
/// first row starts with `first`, the others with `rest`, in the default style. A token wider than
/// the rest of a row starts on the next row.
pub fn wrap_with<S: Copy + Default>(
    spans: Vec<(String, S)>,
    width: usize,
    first: &str,
    rest: &str,
) -> Vec<Vec<(String, S)>> {
    wrap_rule(spans, width, (first, rest), false).0
}

/// The rows of a wrap, each its pieces with their style, and how each row continues the row above
/// it (PANES-70).
pub type Marked<S> = (Vec<Vec<(String, S)>>, Vec<Option<Cont>>);

/// `wrap_with`, with how each row continues the row above it: none for the first row and for a row
/// after a line break of the text (PANES-70).
pub fn wrap_marked<S: Copy + Default>(
    spans: Vec<(String, S)>,
    width: usize,
    first: &str,
    rest: &str,
) -> Marked<S> {
    wrap_rule(spans, width, (first, rest), false)
}

/// `wrap_with` that breaks as type does (UAX #14): a token that does not fit the rest of a row
/// breaks between two wide clusters, as two ideographs are, at the cluster that no longer fits, so
/// that Chinese or Japanese text after a name starts on its row; a token wider than a whole row
/// starts on the row that it comes to and breaks beside a wide cluster, so that a Latin word in it
/// stays whole (A7R-41, A7R-80). A word that fits a row moves whole. No row starts with a closing
/// mark and none ends with an opening bracket (A7R-60): a token with no such break in the rest of
/// a row moves to the next row, and only a full row with no such break cuts at any cluster.
pub fn wrap_filled<S: Copy + Default>(
    spans: Vec<(String, S)>,
    width: usize,
    first: &str,
    rest: &str,
) -> Vec<Vec<(String, S)>> {
    wrap_rule(spans, width, (first, rest), true).0
}

/// The rows that a wrap makes: the rows that are done, the row that it fills and its cells, and how
/// each row continues the row above it.
struct Rows<'a, S> {
    lines: Vec<Vec<(String, S)>>,
    cur: Vec<(String, S)>,
    cur_w: usize,
    rest: &'a str,
    conts: Vec<Option<Cont>>,
}

impl<S: Copy + Default> Rows<'_, S> {
    /// The row is done where the wrap broke the text: the next one starts with `rest` and
    /// continues it.
    fn next_row(&mut self) {
        self.conts.push(Some(self.cont()));
        self.close_row();
    }

    /// The row is done at a line break of the text: the next row starts a line.
    fn end_line(&mut self) {
        self.conts.push(None);
        self.close_row();
    }

    /// How the next row continues the row that is done: after the spaces at its end, the break
    /// was at a space; with none, inside a word (PANES-70). The spaces of the hang that starts the
    /// row (its first piece) are no break.
    fn cont(&self) -> Cont {
        let chars: usize = self.cur.iter().map(|(t, _)| t.chars().count()).sum();
        let spaces = self.cur[1..]
            .iter()
            .rev()
            .flat_map(|(t, _)| t.chars().rev())
            .take_while(|c| *c == ' ')
            .count();
        Cont {
            above: chars - spaces,
            lead: self.rest.chars().count(),
            space: spaces > 0,
        }
    }

    /// The row is done; the next one starts with `rest`.
    fn close_row(&mut self) {
        self.lines.push(mem::take(&mut self.cur));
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
                self.cur.push((mem::take(&mut piece), style));
                self.next_row();
            }
            piece.push_str(cluster);
            self.cur_w += cw;
        }
        self.cur.push((piece, style));
    }

    /// A token of `wrap_filled`: while it does not fit the rest of the row, it breaks at the last
    /// allowed break that fits (`cut_at`): in a token that fits a row only between two wide
    /// clusters, in a wider one beside a wide cluster; with none it moves to the next row, when
    /// that row has more room; on a full row with no such break, or at once for a token with no
    /// such break in a whole row (A7R-90), a token wider than the row breaks at the last allowed
    /// break between any two clusters, else at the last cluster that fits.
    fn fill(&mut self, mut tok: String, style: S, width: usize) {
        loop {
            let w = tok.trim_end().width();
            if self.cur_w + w <= width {
                self.push(tok, style);
                return;
            }
            let room = width.saturating_sub(self.cur_w);
            let whole = w > width.saturating_sub(self.rest.width());
            let moves = self.cur_w > self.rest.width();
            // A token with no break beside a wide cluster in a whole row, as a long link or a long
            // path before ideographs is, is cut on the next row too: it breaks on this one, where
            // the rest of the row has an allowed break.
            let stuck = cut_at(&tok, width.saturating_sub(self.rest.width()), 1).is_none()
                && cut_at(&tok, room, 0).is_some();
            let any = || {
                (whole && (stuck || !moves))
                    .then(|| {
                        cut_at(&tok, room, 0).or_else(|| fitting(&tok, room).last().map(|b| b.2))
                    })
                    .flatten()
            };
            match cut_at(&tok, room, if whole { 1 } else { 2 }).or_else(any) {
                Some(at) => {
                    let tail = tok.split_off(at);
                    self.push(tok, style);
                    self.next_row();
                    tok = tail;
                }
                None if moves => self.next_row(),
                None => {
                    self.hard_break(&tok, style, width);
                    return;
                }
            }
        }
    }
}

/// Chars that start no row in CJK type (UAX #14 CL, CP, EX, IS, NS, CJ): closing marks and quotes,
/// `ー`, iteration and sound marks, small kana.
const NO_START: &str = "，。、．：；！？）」』】〉》〕］｝〙〗〛｠〞〟﹐﹒ー゠・々〜ゝゞヽヾ〻゛゜ぁぃぅぇぉっゃゅょゎゕゖァィゥェォッャュョヮヵヶㇰㇱㇲㇳㇴㇵㇶㇷㇸㇹㇺㇻㇼㇽㇾㇿ";
/// Chars that end no row in CJK type (UAX #14 OP): opening brackets and quotes.
const NO_END: &str = "（「『【〈《〔［｛〘〖〚｟〝";

/// The breaks between two clusters of `tok` that leave at most `room` cells before them: the
/// cluster before, the cluster after, and the byte of the break.
fn fitting(tok: &str, room: usize) -> Vec<(&str, &str, usize)> {
    let clusters: Vec<(usize, &str)> =
        unicode_segmentation::UnicodeSegmentation::grapheme_indices(tok, true).collect();
    let mut used = 0;
    let fits = clusters.windows(2).take_while(|pair| {
        used += pair[0].1.width();
        used <= room
    });
    fits.map(|pair| (pair[0].1, pair[1].1, pair[1].0)).collect()
}

/// A row can break between `before` and `after`: at least `wide` of the two are wide clusters, as
/// ideographs are, which break on both sides while two letters stay together (UAX #14 LB28, LB31);
/// `after` is no closing mark and `before` no opening bracket (LB13, LB14, LB21).
fn breaks_between(before: &str, after: &str, wide: usize) -> bool {
    let opens = before.chars().last().is_some_and(|c| NO_END.contains(c));
    let closes = after.chars().next().is_some_and(|c| NO_START.contains(c));
    [before, after]
        .iter()
        .filter(|cluster| cluster.width() == 2)
        .count()
        >= wide
        && !opens
        && !closes
}

/// The byte where `tok` breaks so that its first part fits `room` cells: the last allowed break
/// that leaves at most `room` cells before it, beside at least `wide` wide clusters.
fn cut_at(tok: &str, room: usize, wide: usize) -> Option<usize> {
    fitting(tok, room)
        .into_iter()
        .rfind(|(before, after, _)| breaks_between(before, after, wide))
        .map(|(_, _, at)| at)
}

/// The wrap of `wrap_with`; with `fill`, the wrap of `wrap_filled`: the rows, and how each
/// continues the row above it.
fn wrap_rule<S: Copy + Default>(
    spans: Vec<(String, S)>,
    width: usize,
    (first, rest): (&str, &str),
    fill: bool,
) -> Marked<S> {
    let mut rows = Rows {
        lines: Vec::new(),
        cur: vec![(first.to_string(), S::default())],
        cur_w: first.width(),
        rest,
        conts: vec![None],
    };
    // Break into (text, style) tokens at spaces, keeping trailing spaces; `None` is a `\n`.
    let tokens = spans.iter().flat_map(|(content, style)| {
        content.split('\n').enumerate().flat_map(move |(i, line)| {
            let pieces = line
                .split_inclusive(' ')
                .map(move |p| Some((p.to_string(), *style)));
            (i > 0).then_some(None).into_iter().chain(pieces)
        })
    });
    let start = rest.width().max(first.width());
    for tok in tokens.collect::<Vec<_>>() {
        let Some((tok, style)) = tok else {
            rows.end_line();
            continue;
        };
        if fill {
            rows.fill(tok, style, width);
            continue;
        }
        let w = tok.trim_end().width();
        if rows.cur_w + w > width && rows.cur_w > start {
            rows.next_row();
        }
        if w > width.saturating_sub(rows.cur_w) && w > 0 {
            rows.hard_break(&tok, style, width);
        } else {
            rows.push(tok, style);
        }
    }
    rows.lines.push(rows.cur);
    (rows.lines, rows.conts)
}

/// Word-wrap pieces to `width` columns: the rows with no theme (MODEL-7), each with how it
/// continues the row above it (PANES-70).
pub fn wrap_rows(pieces: Vec<Piece>, width: usize, first: &str, rest: &str) -> Vec<Row> {
    let (rows, conts) = wrap_marked(pieces, width, first, rest);
    rows.into_iter()
        .zip(conts)
        .map(|(pieces, cont)| Row {
            cont,
            ..Row::of(pieces)
        })
        .collect()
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
                    out.last_mut()
                        .expect("one row")
                        .push((mem::take(&mut buf), tone));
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
    pieces.push(piece(
        " ".repeat(width.saturating_sub(used)),
        Ink::default(),
    ));
    Row::of(pieces).filled(fill)
}

#[cfg(test)]
#[path = "wrap_tests.rs"]
mod tests;
