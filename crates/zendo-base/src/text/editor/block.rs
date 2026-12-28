//! The block of markdown at the cursor, as the line ends of write mode see it (TEXT-19 to
//! TEXT-26): a line end parts or goes on with a paragraph, a heading, a quote or an item, and is
//! one line end in code, the front matter, HTML and a table.
use super::{Editor, fence::fence, list};
use crate::text::markdown;

/// What a line end does at the cursor: the kind of the block there.
pub(super) enum Kind {
    /// A line of code or a fence: the line end of code (TEXT-7, TEXT-26).
    Code,
    /// The front matter, HTML, a table row but the end of the last: one line end (TEXT-26).
    Plain,
    /// An empty line (TEXT-21).
    Empty,
    /// An item or a quote line with no text: the list or the quote ends (TEXT-8, TEXT-9,
    /// TEXT-12).
    Ends,
    /// A block of prose, or the end of the last row of a table.
    Prose(Flow),
}

/// A block of prose: its first and last line, and its form.
pub(super) struct Flow {
    pub(super) top: usize,
    pub(super) bottom: usize,
    pub(super) form: Form,
}

pub(super) enum Form {
    Paragraph,
    /// A heading, or the end of the last row of a table: one line (TEXT-23, TEXT-24).
    Single,
    Quote,
    /// An item: the marker of the next item, and whether an empty line parts the items.
    Item {
        next: String,
        loose: bool,
    },
    /// A later paragraph of an item: the marker of the next item (TEXT-25).
    Later {
        next: String,
    },
}

pub(super) fn blank(line: &str) -> bool {
    line.trim().is_empty()
}

pub(super) fn indent(line: &str) -> &str {
    &line[..line.len() - line.trim_start().len()]
}

/// The `>` of a quote line, with the whitespace around them: `"> > "`.
pub(super) fn quote_prefix(line: &str) -> &str {
    let body = line.trim_start_matches([' ', '>', '\t']);
    &line[..line.len() - body.len()]
}

fn is_quote(line: &str) -> bool {
    line.trim_start().starts_with('>')
}

/// A quote line with no text: `>` or `> `.
pub(super) fn bare_quote(line: &str) -> bool {
    is_quote(line) && quote_prefix(line).len() == line.len()
}

/// The chars of a heading before its text: the indent, the `#` and the spaces after them.
pub(super) fn heading_lead(line: &str) -> Option<usize> {
    let t = line.trim_start();
    let hashes = t.chars().take_while(|c| *c == '#').count();
    let rest = &t[hashes..];
    ((1..=6).contains(&hashes) && (rest.is_empty() || rest.starts_with(' ')))
        .then(|| line.len() - rest.trim_start().len())
}

/// The marker of a list item: its length in chars and the marker of the next item.
pub(super) fn item(line: &str) -> Option<(usize, String)> {
    list::marker(line).filter(|_| !is_quote(line))
}

fn is_rule(t: &str) -> bool {
    let chars: Vec<char> = t.chars().filter(|c| !c.is_whitespace()).collect();
    chars.len() >= 3 && matches!(chars[0], '-' | '*' | '_') && chars.iter().all(|c| *c == chars[0])
}

/// A line that starts a block of its own, so it never goes on with the line before it.
fn starts_block(line: &str) -> bool {
    let t = line.trim_start();
    blank(line)
        || heading_lead(line).is_some()
        || item(line).is_some()
        || is_quote(line)
        || fence(line).is_some()
        || t.starts_with('|')
        || t.starts_with('<')
        || is_rule(t)
}

/// A line that the next line can go on with: a line of a paragraph or of an item.
fn opens(line: &str) -> bool {
    let t = line.trim_start();
    !blank(line)
        && heading_lead(line).is_none()
        && !is_quote(line)
        && fence(line).is_none()
        && !t.starts_with('|')
        && !t.starts_with('<')
        && !is_rule(t)
}

/// The first line of the paragraph of the line `row`.
fn top_of(lines: &[String], row: usize) -> usize {
    (1..=row)
        .rev()
        .take_while(|r| !starts_block(&lines[*r]) && opens(&lines[r - 1]))
        .last()
        .map_or(row, |r| r - 1)
}

/// The line of the item that holds the line `row`: the item line itself, a line that goes on
/// with it, or an indented paragraph after an empty line under it.
fn item_of(lines: &[String], row: usize) -> Option<usize> {
    let top = top_of(lines, row);
    if item(&lines[top]).is_some() {
        return Some(top);
    }
    let above = (0..top).rev().find(|r| !blank(&lines[*r]))?;
    let later = !indent(&lines[top]).is_empty() && above + 1 < top;
    later.then(|| item_of(lines, above)).flatten()
}

/// The front matter holds the line `row`: from the first `---` to the one that closes it.
fn in_front(lines: &[String], row: usize) -> bool {
    lines[0].trim() == "---" && !lines[1..row.max(1)].iter().any(|l| l.trim() == "---")
}

impl Editor {
    /// The kind of the block at the cursor.
    pub(super) fn kind(&self) -> Kind {
        let (lines, row) = (&self.lines, self.row);
        let line = &lines[row];
        if self.in_fence() || fence(line).is_some() {
            return Kind::Code;
        }
        if in_front(lines, row) || line.trim_start().starts_with('<') {
            return Kind::Plain;
        }
        if blank(line) {
            return Kind::Empty;
        }
        if markdown::table_line(lines, row) {
            let last = row + 1 == lines.len() || !markdown::table_line(lines, row + 1);
            return if last && self.col >= self.len(row) {
                Kind::Prose(self.single())
            } else {
                Kind::Plain
            };
        }
        if bare_quote(line) || item(line).is_some_and(|(len, _)| len == self.len(row)) {
            return Kind::Ends;
        }
        if is_quote(line) {
            return Kind::Prose(self.quote());
        }
        if heading_lead(line).is_some() {
            return Kind::Prose(self.single());
        }
        Kind::Prose(self.paragraph())
    }

    fn single(&self) -> Flow {
        Flow {
            top: self.row,
            bottom: self.row,
            form: Form::Single,
        }
    }

    /// The quote paragraph at the cursor: its lines with text.
    fn quote(&self) -> Flow {
        let text = |r: &usize| is_quote(&self.lines[*r]) && !bare_quote(&self.lines[*r]);
        let top = (0..self.row).rev().take_while(text).last();
        let bottom = (self.row + 1..self.lines.len()).take_while(text).last();
        Flow {
            top: top.unwrap_or(self.row),
            bottom: bottom.unwrap_or(self.row),
            form: Form::Quote,
        }
    }

    /// The paragraph at the cursor, of an item or not.
    fn paragraph(&self) -> Flow {
        let lines = &self.lines;
        let top = top_of(lines, self.row);
        let bottom = (self.row + 1..lines.len())
            .take_while(|r| !starts_block(&lines[*r]))
            .last()
            .unwrap_or(self.row);
        let next_of = |r: usize| item(&lines[r]).map(|(_, next)| next);
        let form = match (next_of(top), item_of(lines, top)) {
            (Some(next), _) => Form::Item {
                next,
                loose: self.loose(top, bottom),
            },
            (None, Some(owner)) => Form::Later {
                next: next_of(owner).unwrap_or_default(),
            },
            (None, None) => Form::Paragraph,
        };
        Flow { top, bottom, form }
    }

    /// An empty line parts the item of the lines `top` to `bottom` from the item before or after
    /// it.
    fn loose(&self, top: usize, bottom: usize) -> bool {
        let lines = &self.lines;
        let before = top >= 2 && blank(&lines[top - 1]) && !blank(&lines[top - 2]);
        let after = bottom + 2 < lines.len() && blank(&lines[bottom + 1]);
        (before && item_of(lines, top - 2).is_some())
            || (after && item(&lines[bottom + 2]).is_some())
    }
}
