//! The rows of a hover, with no theme (MODEL-7): its markdown as read mode renders a note, its code
//! in the colors of the language of the file (NAV-11, NAV-17). The view styles them.
use crate::text::ink::Row;
use crate::text::markdown;
use crate::text::markdown::{FILE_FENCE, Opener, fence_info};
use std::collections::HashSet;
use std::mem;
use unicode_width::UnicodeWidthStr;

/// The markdown of a hover for the renderer: each fence that names no language gets the language
/// of the file, `lang`, and every fence the colors of a whole file, where every language is on. The
/// fences open and close by the rule of read mode (NOTE-54).
pub(in crate::core) fn fenced(text: &str, lang: &str) -> String {
    let mut open = None;
    text.lines()
        .map(|l| match (open, Opener::after(open, l)) {
            (None, Some(o)) => {
                open = Some(o);
                let named = fence_info(l).0;
                let lang = if named.is_empty() {
                    lang
                } else {
                    named.as_str()
                };
                format!("{}{lang} {FILE_FENCE}", o.marks())
            }
            (_, after) => {
                open = after;
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The rows of the markdown `text` at `width` cells. The rows of the fences, with the name of the
/// language, do not show: the code shows alone.
fn rows_at(text: &str, lang: &str, width: usize) -> Vec<Row> {
    let src = markdown::plain(&fenced(text, lang));
    let r = markdown::inked(&src, width.max(1), false);
    let mut open = None;
    let fences: HashSet<usize> = src
        .iter()
        .zip(&r.rows)
        // A line that opens or closes a fence changes the open fence.
        .filter(|((l, _), _)| {
            let after = Opener::after(open, l);
            after != mem::replace(&mut open, after)
        })
        .map(|(_, row)| *row)
        .collect();
    r.lines
        .into_iter()
        .enumerate()
        .filter(|(row, _)| !fences.contains(row))
        .map(|(_, row)| row)
        .collect()
}

/// The rows of a hover with the markdown `text` in a file of the language `lang`, at most `most`
/// cells wide, and the width of its widest row: the rows are laid again at that width, so that the
/// hover is no wider than its text. None when the text is empty (NAV-15).
pub(in crate::core) fn lay(text: &str, lang: &str, most: usize) -> Option<(Vec<Row>, usize)> {
    if text.trim().is_empty() || most == 0 {
        return None;
    }
    let width = rows_at(text, lang, most)
        .iter()
        .map(|r| r.text.trim_end().width())
        .max()
        .unwrap_or(0)
        .clamp(1, most);
    Some((rows_at(text, lang, width), width))
}

#[cfg(test)]
#[path = "code_hover_lay_tests.rs"]
mod tests;
