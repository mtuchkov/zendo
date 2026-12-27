//! The text of rows that the word wrap broke, as the source holds it (PANES-70, PANES-71): a row
//! that the wrap continued joins the row above it with the space of the break, or with nothing
//! after a cut inside a word, a path or a link; every other row starts a line of its own.

/// How a row continues the row above it after a break of the word wrap (PANES-70). A row that
/// starts a line of the text, such as the first row of a paragraph, of a list item or of a line of
/// code, has none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cont {
    /// The chars of the row above that hold its text: no space of the break and no pad after them.
    pub above: usize,
    /// The chars at the start of this row that the wrap put before its text: the hang of a list
    /// item, the bar of a quote.
    pub lead: usize,
    /// The wrap broke at a space, which the text holds between the two rows; else it cut a word,
    /// a path or a link, and the text goes on with no char between the rows.
    pub space: bool,
}

/// One row of a text: its chars, how it continues the row above it, and the chars `from..to` of
/// it that the text takes (`to` may be past its end).
#[derive(Clone, Copy, Debug)]
pub struct Part<'a> {
    pub text: &'a str,
    pub cont: Option<Cont>,
    pub from: usize,
    pub to: usize,
}

impl<'a> Part<'a> {
    /// The whole row `text`.
    pub fn whole(text: &'a str, cont: Option<Cont>) -> Part<'a> {
        Part {
            text,
            cont,
            from: 0,
            to: usize::MAX,
        }
    }
}

/// The text of the rows `parts`, in order: each row that continues the row before it joins it as
/// its `Cont` tells, with no char of the lead of the wrap; each other row starts a new line. A row
/// that ends a line loses the spaces at its end.
pub fn joined(parts: &[Part]) -> String {
    joined_at(parts, (0, 0)).0
}

/// The text of `parts` as `joined` gives it, and the char in it of the char `at.1` of the part
/// `at.0`: a char in the lead of the wrap is the first char of the text of its row.
pub fn joined_at(parts: &[Part], (part, char): (usize, usize)) -> (String, usize) {
    let (mut out, mut place) = (String::new(), 0);
    for (i, p) in parts.iter().enumerate() {
        let next = parts.get(i + 1).and_then(|n| n.cont);
        let from = p.from.max(p.cont.map_or(0, |c| c.lead));
        let to = next.map_or(p.to, |n| p.to.min(n.above));
        let chars: String = p
            .text
            .chars()
            .skip(from)
            .take(to.saturating_sub(from))
            .collect();
        let text = match next {
            Some(n) if !n.space => chars.as_str(),
            _ => chars.trim_end(),
        };
        match (i, p.cont) {
            (0, _) => {}
            (_, Some(c)) if c.space => out.push(' '),
            (_, Some(_)) => {}
            (_, None) => out.push('\n'),
        }
        if i == part {
            let n = text.chars().count();
            place = out.chars().count() + char.saturating_sub(from).min(n);
        }
        out.push_str(text);
    }
    (out, place)
}

/// The rows of the line of the text that holds the row `row` of the `count` rows whose
/// continuations `cont` gives: from the row that starts it to the last row that continues it
/// (PANES-71).
pub fn line_around(
    row: usize,
    count: usize,
    cont: impl Fn(usize) -> Option<Cont>,
) -> (usize, usize) {
    let first = (1..=row).rev().find(|&r| cont(r).is_none()).unwrap_or(0);
    let last = (row + 1..count)
        .take_while(|&r| cont(r).is_some())
        .last()
        .unwrap_or(row);
    (first, last)
}

#[cfg(test)]
#[path = "rejoin_tests.rs"]
mod tests;
