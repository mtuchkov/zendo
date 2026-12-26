//! The places in the text of a config where a new record of a list goes (docs/zendo/trust-records.md,
//! TRUST-5): the ends of the settings, the table headers, and the lines around them.

use toml_edit::{Item, Table};

/// The ends of the values of the table `t`, with the values of its dotted keys.
pub(super) fn ends(t: &Table) -> Vec<usize> {
    t.iter()
        .flat_map(|(_, item)| match item {
            Item::Value(v) => v.span().map(|s| s.end).into_iter().collect(),
            Item::Table(sub) if sub.is_dotted() => ends(sub),
            _ => Vec::new(),
        })
        .collect()
}

/// The ends of the settings that stand before the first table header.
pub(super) fn root_values(root: &Table) -> Vec<usize> {
    ends(root)
}

/// The starts of the table headers of the document.
pub(super) fn headers(t: &Table) -> Vec<usize> {
    let of = |sub: &Table| {
        sub.span()
            .map(|s| s.start)
            .into_iter()
            .chain(headers(sub))
            .collect::<Vec<_>>()
    };
    t.iter()
        .flat_map(|(_, item)| match item {
            Item::Table(sub) if !sub.is_dotted() => of(sub),
            Item::ArrayOfTables(tables) => tables.iter().flat_map(of).collect(),
            Item::Table(sub) => headers(sub),
            _ => Vec::new(),
        })
        .collect()
}

/// The start of the line after the one that holds `at`; the end of the text without one.
pub(super) fn line_end(body: &str, at: usize) -> usize {
    body[at..].find('\n').map_or(body.len(), |i| at + i + 1)
}

/// `put` for the place after the line of `at`: with a line end before it when that line has none.
pub(super) fn with_line_end(body: &str, at: usize, nl: &str, put: String) -> String {
    if body[at..].contains('\n') {
        return put;
    }
    // The last line of the file: the new line goes after it, and the file keeps no line end at its
    // end when it had none.
    format!("{nl}{}", put.strip_suffix(nl).unwrap_or(&put))
}

/// The start of the comment lines that stand on the table header at `header`, without a line
/// between them, not before `from`.
fn above(body: &str, header: usize, from: usize) -> usize {
    let mut at = body[..header].rfind('\n').map_or(0, |i| i + 1);
    while at > from {
        let line = body[..at - 1].rfind('\n').map_or(0, |i| i + 1);
        if line < from || !body[line..at].trim_start().starts_with('#') {
            break;
        }
        at = line;
    }
    at
}

/// A new table `table` after the line of `from`, the end of the last table of the list: before
/// the next table header `next` and its comment lines, or at the end of the text.
pub(super) fn after_line(
    body: &str,
    from: usize,
    nl: &str,
    table: &str,
    next: Option<usize>,
) -> (usize, String) {
    let line = line_end(body, from);
    match next {
        Some(next) => {
            let at = above(body, next, line).max(line);
            let blank = body[..at].ends_with(&format!("{nl}{nl}"));
            (at, format!("{}{table}{nl}", if blank { "" } else { nl }))
        }
        None if body.ends_with('\n') => (body.len(), format!("{nl}{table}")),
        // The file keeps no line end at its end when it had none.
        None => (
            body.len(),
            format!("{nl}{nl}{}", table.strip_suffix(nl).unwrap_or(table)),
        ),
    }
}

/// A new list `line` in a file without a setting before its first table at `first`: above that
/// table and its comment lines. A comment at the top of the file is the head of the file, so the
/// list goes after it.
pub(super) fn new_list(
    body: &str,
    first: Option<usize>,
    nl: &str,
    line: String,
) -> (usize, String) {
    match first.map(|h| (h, above(body, h, 0))) {
        Some((header, 0)) => {
            let at = body[..header].rfind('\n').map_or(0, |i| i + 1);
            (at, format!("{line}{nl}"))
        }
        Some((_, at)) => (at, format!("{line}{nl}")),
        None if body.ends_with('\n') => (body.len(), line),
        None => (
            body.len(),
            format!("{nl}{}", line.strip_suffix(nl).unwrap_or(&line)),
        ),
    }
}
