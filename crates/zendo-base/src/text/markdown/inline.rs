//! Inline markdown: emphasis, code, links, chips of EARS keywords.
use super::{EARS, Hue, Ink, Piece, piece};
use std::cell::RefCell;
use std::mem;

/// Inline styling: `code`, **bold**, [[link]], [text](url), #tag, EARS words; over the ink `base`.
pub fn inline(s: &str, base: Ink) -> Vec<Piece> {
    let mut spans: Vec<Piece> = Vec::new();
    let mut buf = String::new();
    let text = Text::new(s);
    let mut i = 0;
    let flush = |buf: &mut String, spans: &mut Vec<Piece>| {
        if !buf.is_empty() {
            spans.extend(words(buf, base));
            buf.clear();
        }
    };
    while i < text.chars.len() {
        if let Some((marked, n)) = emphasis(&text, i, base).or_else(|| link(&text, i, base)) {
            flush(&mut buf, &mut spans);
            spans.extend(marked);
            i += n;
            continue;
        }
        buf.push(text.chars[i]);
        i += 1;
    }
    flush(&mut buf, &mut spans);
    spans
}

/// A line for its marks: its chars, the byte where each starts, and the last place where each
/// closing mark was looked for: from a byte, its next byte or none. A mark looks at the rest of the
/// line with no copy of it, and a closing mark is looked for once over the line (BUDGET-1).
struct Text<'a> {
    s: &'a str,
    chars: Vec<char>,
    bytes: Vec<usize>,
    found: RefCell<Vec<(&'static str, usize, Option<usize>)>>,
}

impl<'a> Text<'a> {
    fn new(s: &'a str) -> Self {
        let (bytes, chars) = s.char_indices().unzip();
        Text {
            s,
            chars,
            bytes,
            found: Default::default(),
        }
    }

    /// The line from its char `i`.
    fn rest(&self, i: usize) -> &'a str {
        &self.s[self.bytes.get(i).copied().unwrap_or(self.s.len())..]
    }

    /// `mark` in the line from the byte `from` of `rest`, which starts at the char `i`: its byte in
    /// `rest`.
    fn find(&self, i: usize, from: usize, mark: &'static str) -> Option<usize> {
        let base = self.bytes.get(i).copied().unwrap_or(self.s.len());
        let start = base + from;
        // A search of the mark from an earlier byte whose answer is still ahead answers this one.
        let known = self
            .found
            .borrow()
            .iter()
            .find(|(m, at, next)| *m == mark && *at <= start && next.is_none_or(|n| n >= start))
            .map(|(_, _, next)| *next);
        let next = known.unwrap_or_else(|| {
            let next = self.s[start..].find(mark).map(|at| at + start);
            let mut found = self.found.borrow_mut();
            found.retain(|(m, _, _)| *m != mark);
            found.push((mark, start, next));
            next
        });
        next.map(|at| at - base)
    }
}

/// Code, bold, italic and underline at `i`: the spans and the chars they take.
fn emphasis(text: &Text, i: usize, base: Ink) -> Option<(Vec<Piece>, usize)> {
    let (chars, c) = (&text.chars, text.chars[i]);
    // Only these chars start a mark.
    if !matches!(c, '`' | '*' | '<' | '_') {
        return None;
    }
    let rest = text.rest(i);
    if c == '`'
        && let Some(end) = text.find(i, 1, "`")
    {
        let code = &rest[1..end];
        return Some((
            vec![piece(format!(" {code} "), base.bg(Hue::Panel))],
            code.chars().count() + 2,
        ));
    }
    if rest.starts_with("***")
        && let Some(end) = text.find(i, 3, "***")
    {
        let inner = &rest[3..end];
        return Some((
            inline(inner, base.bold().italic()),
            inner.chars().count() + 6,
        ));
    }
    if rest.starts_with("<u>")
        && let Some(end) = text.find(i, 3, "</u>")
    {
        let inner = &rest[3..end];
        return Some((inline(inner, base.underlined()), inner.chars().count() + 7));
    }
    // *italic* and _italic_: the mark touches the word on both sides; _ only at a word edge.
    let edge = i == 0 || !chars[i - 1].is_alphanumeric();
    let mark = if c == '*' { "*" } else { "_" };
    if (c == '*' && !rest.starts_with("**") || c == '_' && edge)
        && chars
            .get(i + 1)
            .is_some_and(|n| !n.is_whitespace() && *n != c)
        && let Some(end) = text.find(i, 1, mark)
        && end > 1
        && !rest[1..end].ends_with(' ')
        && (c == '*' || !rest[end + 1..].starts_with(|n: char| n.is_alphanumeric()))
    {
        let inner = &rest[1..end];
        return Some((inline(inner, base.italic()), inner.chars().count() + 2));
    }
    if rest.starts_with("**")
        && let Some(end) = text.find(i, 2, "**")
    {
        let inner = &rest[2..end];
        return Some((inline(inner, base.bold()), inner.chars().count() + 4));
    }
    None
}

/// `[[name]]` and `[text](url)` at `i`: the link text and the chars it takes.
fn link(text: &Text, i: usize, base: Ink) -> Option<(Vec<Piece>, usize)> {
    if text.chars[i] != '[' {
        return None;
    }
    let link = base.fg(Hue::Acc2).underlined();
    let rest = text.rest(i);
    if rest.starts_with("[[")
        && let Some(end) = text.find(i, 0, "]]")
    {
        let name = &rest[2..end];
        return Some((vec![piece(name, link)], name.chars().count() + 4));
    }
    if let Some(close) = text.find(i, 0, "](")
        && let Some(end) = text.find(i, close, ")")
    {
        let text = &rest[1..close];
        return Some((vec![piece(text, link)], rest[..end + 1].chars().count()));
    }
    None
}

/// Split plain text into words so tags and EARS keywords get their own style.
pub(super) fn words(s: &str, base: Ink) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::new();
    let mut plain = String::new();
    for part in s.split_inclusive(' ') {
        let word = part.trim_end();
        let bare = word.trim_end_matches([',', '.', ':', ';']);
        let special = if bare.len() > 1
            && bare.starts_with('#')
            && bare[1..]
                .chars()
                .all(|c| c.is_alphanumeric() || c == '-' || c == '_')
        {
            Some(base.fg(Hue::Acc2))
        } else if EARS.contains(&bare) {
            Some(base.fg(Hue::Dim))
        } else {
            None
        };
        match special {
            Some(style) => {
                if !plain.is_empty() {
                    out.push(piece(mem::take(&mut plain), base));
                }
                out.push(piece(bare, style));
                plain.push_str(&part[bare.len()..]);
            }
            None => plain.push_str(part),
        }
    }
    if !plain.is_empty() {
        out.push(piece(plain, base));
    }
    out
}
