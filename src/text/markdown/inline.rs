//! Inline markdown: emphasis, code, links, chips of EARS keywords.
use super::*;

/// Inline styling: `code`, **bold**, [[link]], [text](url), #tag, EARS words.
pub fn inline(s: &str, base: Style, t: &Theme) -> Vec<Span<'static>> {
    let mut spans: Vec<Span<'static>> = Vec::new();
    let mut buf = String::new();
    let text = Text::new(s);
    let mut i = 0;
    let flush = |buf: &mut String, spans: &mut Vec<Span<'static>>| {
        if !buf.is_empty() {
            spans.extend(words(buf, base, t));
            buf.clear();
        }
    };
    while i < text.chars.len() {
        if let Some((marked, n)) = emphasis(&text, i, base, t).or_else(|| link(&text, i, base, t)) {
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
    found: std::cell::RefCell<Vec<(&'static str, usize, Option<usize>)>>,
}

impl<'a> Text<'a> {
    fn new(s: &'a str) -> Self {
        let (bytes, chars) = s.char_indices().unzip();
        Text { s, chars, bytes, found: Default::default() }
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
        let known = self.found.borrow().iter().find(|(m, at, next)| *m == mark && *at <= start && next.is_none_or(|n| n >= start)).map(|(_, _, next)| *next);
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
fn emphasis(text: &Text, i: usize, base: Style, t: &Theme) -> Option<(Vec<Span<'static>>, usize)> {
    let (chars, c) = (&text.chars, text.chars[i]);
    // Only these chars start a mark.
    if !matches!(c, '`' | '*' | '<' | '_') {
        return None;
    }
    let rest = text.rest(i);
    if c == '`'
        && let Some(end) = text.find(i, 1, "`") {
            let code = &rest[1..end];
            return Some((vec![Span::styled(format!(" {code} "), base.bg(t.panel))], code.chars().count() + 2));
        }
    if rest.starts_with("***")
        && let Some(end) = text.find(i, 3, "***") {
            let inner = &rest[3..end];
            return Some((inline(inner, base.add_modifier(Modifier::BOLD | Modifier::ITALIC), t), inner.chars().count() + 6));
        }
    if rest.starts_with("<u>")
        && let Some(end) = text.find(i, 3, "</u>") {
            let inner = &rest[3..end];
            return Some((inline(inner, base.add_modifier(Modifier::UNDERLINED), t), inner.chars().count() + 7));
        }
    // *italic* and _italic_: the mark touches the word on both sides; _ only at a word edge.
    let edge = i == 0 || !chars[i - 1].is_alphanumeric();
    let mark = if c == '*' { "*" } else { "_" };
    if (c == '*' && !rest.starts_with("**") || c == '_' && edge)
        && chars.get(i + 1).is_some_and(|n| !n.is_whitespace() && *n != c)
        && let Some(end) = text.find(i, 1, mark)
        && end > 1
        && !rest[1..end].ends_with(' ')
        && (c == '*' || !rest[end + 1..].starts_with(|n: char| n.is_alphanumeric())) {
            let inner = &rest[1..end];
            return Some((inline(inner, base.add_modifier(Modifier::ITALIC), t), inner.chars().count() + 2));
        }
    if rest.starts_with("**")
        && let Some(end) = text.find(i, 2, "**") {
            let inner = &rest[2..end];
            return Some((inline(inner, base.add_modifier(Modifier::BOLD), t), inner.chars().count() + 4));
        }
    None
}

/// `[[name]]` and `[text](url)` at `i`: the link text and the chars it takes.
fn link(text: &Text, i: usize, base: Style, t: &Theme) -> Option<(Vec<Span<'static>>, usize)> {
    if text.chars[i] != '[' {
        return None;
    }
    let link = base.fg(t.acc2).add_modifier(Modifier::UNDERLINED);
    let rest = text.rest(i);
    if rest.starts_with("[[")
        && let Some(end) = text.find(i, 0, "]]") {
            let name = &rest[2..end];
            return Some((vec![Span::styled(name.to_string(), link)], name.chars().count() + 4));
        }
    if let Some(close) = text.find(i, 0, "](")
        && let Some(end) = text.find(i, close, ")") {
            let text = &rest[1..close];
            return Some((vec![Span::styled(text.to_string(), link)], rest[..end + 1].chars().count()));
        }
    None
}

/// Split plain text into words so tags and EARS keywords get their own style.
pub(super) fn words(s: &str, base: Style, t: &Theme) -> Vec<Span<'static>> {
    let mut out: Vec<Span<'static>> = Vec::new();
    let mut plain = String::new();
    for piece in s.split_inclusive(' ') {
        let word = piece.trim_end();
        let bare = word.trim_end_matches([',', '.', ':', ';']);
        let special = if bare.len() > 1 && bare.starts_with('#') && bare[1..].chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') {
            Some(base.fg(t.acc2))
        } else if EARS.contains(&bare) {
            Some(base.fg(t.dim))
        } else {
            None
        };
        match special {
            Some(style) => {
                if !plain.is_empty() {
                    out.push(Span::styled(std::mem::take(&mut plain), base));
                }
                out.push(Span::styled(bare.to_string(), style));
                plain.push_str(&piece[bare.len()..]);
            }
            None => plain.push_str(piece),
        }
    }
    if !plain.is_empty() {
        out.push(Span::styled(plain, base));
    }
    out
}
