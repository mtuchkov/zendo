//! The lines of a table that write mode does not break when they get longer than the text column
//! (NOTE-29): the lines of each form of table, and the lines that start one before it is whole.
use super::Opener;
use super::table_dash::{columns, rule};
use super::table_find::{Finder, Part};

/// Whether the line `row` of `lines` is a line of a table but its caption, a row of dashes of two
/// groups or more, or a line under such a row or under a top rule over a head, before the next
/// blank line.
pub(crate) fn table_line(lines: &[String], row: usize) -> bool {
    if columns(lines.get(row).map(String::as_str)).is_some() || under_rule(lines, row) {
        return true;
    }
    let (mut finder, mut fence, mut i) = (Finder::default(), None, 0);
    while i <= row {
        let Some(m) = finder.find(lines, i, fence.is_some()) else {
            fence = Opener::after(fence, &lines[i]);
            i += 1;
            continue;
        };
        if row < i + m.parts.len() {
            return !matches!(m.parts[row - i], Part::Caption | Part::Skip);
        }
        i += m.parts.len();
    }
    false
}

/// Whether a row of dashes of two groups comes before the line `row` with no blank line between
/// them, or a top rule whose next line has columns, as the head of a table: two spaces between
/// words. Prose under a rule, or under the end of the front matter, has none (NOTE-29).
fn under_rule(lines: &[String], row: usize) -> bool {
    let run = lines
        .get(..row)
        .unwrap_or_default()
        .iter()
        .enumerate()
        .rev()
        .take_while(|(_, l)| !l.trim().is_empty());
    let columns_under = |k: usize| lines.get(k + 1).is_some_and(|l| l.trim().contains("  "));
    let dashes = |(k, l): (usize, &String)| {
        columns(Some(l)).is_some() || (rule(Some(l)) && columns_under(k))
    };
    { run }.any(dashes)
}
