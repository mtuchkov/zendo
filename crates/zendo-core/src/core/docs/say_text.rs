//! The words of "say it here" (NOTE-25, NOTE-26, NOTE-33, NOTE-44): the label of the chip, the
//! default question, and the context that the agent gets with the idea of the user: the place, the
//! paragraphs or the code around it, and the task. The docs group builds them from its own text
//! (seam 1).
use crate::core::shared::chip_text::{task_label, text_head};

/// The default question that say here puts into the chat input after its chip, selected.
pub const SAY_HERE: &str =
    "Write here what fits between the paragraph above and the paragraph below.";
pub(in crate::core) const SAY_DIFFERENTLY: &str =
    "Write the selected text again, clearer and shorter.";

/// The default question of say here in a code file.
const SAY_HERE_CODE: &str =
    "Write here the code that fits between the code above and the code below.";
const SAY_DIFFERENTLY_CODE: &str = "Write the selected code again, clearer and simpler.";

/// The default question of say here: about text in a note, about code in a code file (NOTE-33,
/// NOTE-44).
pub(super) fn default_question(rewrite: bool, code: bool) -> &'static str {
    match (rewrite, code) {
        (false, false) => SAY_HERE,
        (true, false) => SAY_DIFFERENTLY,
        (false, true) => SAY_HERE_CODE,
        (true, true) => SAY_DIFFERENTLY_CODE,
    }
}

/// The chip of say here: what the agent does, the place of the mark (line and column), and with a
/// selection its first chars, as `write here :386:5` or `rewrite this :12:5 IF a legal hold…`
/// (NOTE-25, NOTE-26, CLAUDE-87).
pub(super) fn say_label((line, col): (usize, usize), picked: Option<&str>) -> String {
    let place = format!(":{}:{}", line + 1, col + 1);
    match picked.map(text_head) {
        None => task_label("write here", &place),
        Some(head) => task_label("rewrite this", &format!("{place} {head}")),
    }
}

fn blank(lines: &[&str], i: usize) -> bool {
    lines.get(i).is_none_or(|l| l.trim().is_empty())
}

/// The paragraph at line `i`: its first and last line. `None` on a blank line.
pub(super) fn paragraph(lines: &[&str], i: usize) -> Option<(usize, usize)> {
    if blank(lines, i) {
        return None;
    }
    let start = (0..=i).rev().take_while(|k| !blank(lines, *k)).last()?;
    let end = (i..lines.len()).take_while(|k| !blank(lines, *k)).last()?;
    Some((start, end))
}

/// The paragraph that ends before line `i`.
fn paragraph_before(lines: &[&str], i: usize) -> Option<(usize, usize)> {
    (0..i)
        .rev()
        .find(|k| !blank(lines, *k))
        .and_then(|k| paragraph(lines, k))
}

/// The paragraph that starts after line `i`.
fn paragraph_after(lines: &[&str], i: usize) -> Option<(usize, usize)> {
    (i + 1..lines.len())
        .find(|k| !blank(lines, *k))
        .and_then(|k| paragraph(lines, k))
}

fn quote(lines: &[&str], p: Option<(usize, usize)>) -> String {
    match p {
        Some((a, b)) => lines[a..=b].iter().map(|l| format!("> {l}\n")).collect(),
        None => "(none)\n".to_string(),
    }
}

/// Where the cursor is, for the agent: the line and the column, from 1.
pub(super) fn cursor_place(rel: &str, (line, col): (usize, usize)) -> String {
    format!(
        "The cursor is at line {}, column {} of {rel}.",
        line + 1,
        col + 1
    )
}

/// The words of the context: of a document, or of a code file (NOTE-44).
struct Words {
    /// What a quote is: `paragraph` or `code`.
    unit: &'static str,
    /// What the user selects: `text` or `code`.
    selected: &'static str,
    /// The heads of the quotes around a selection.
    around: [&'static str; 3],
    /// The task at the mark and the task of a selection, for the file `rel`.
    tasks: [fn(&str) -> String; 2],
}

const DOCUMENT: Words = Words {
    unit: "paragraph",
    selected: "text",
    around: [
        "The paragraphs around it",
        "The paragraph before them",
        "The paragraph after them",
    ],
    tasks: [
        |rel| {
            format!(
                "Turn the idea of the user into text for this place. Connect it with the paragraph above and the paragraph below, and keep the style and the level of detail of the document. Propose it as one edit of {rel} that inserts the text at the mark. Change nothing else."
            )
        },
        |rel| {
            format!(
                "Write the selected text again so that it says what the user wants. Connect it with the text around it, and keep the style and the level of detail of the document. Propose it as one edit of {rel} that replaces the selected text. Change nothing else."
            )
        },
    ],
};

const CODE: Words = Words {
    unit: "code",
    selected: "code",
    around: [
        "The code around it",
        "The code before it",
        "The code after it",
    ],
    tasks: [
        |rel| {
            format!(
                "Turn the idea of the user into code for this place. Fit it to the code above and below, and follow the conventions of the file. Propose it as one edit of {rel} that inserts the code at the mark. Change nothing else."
            )
        },
        |rel| {
            format!(
                "Write the selected code again so that it does what the user wants. Fit it to the code around it, and follow the conventions of the file. Propose it as one edit of {rel} that replaces the selected code. Change nothing else."
            )
        },
    ],
};

/// What the agent gets with the idea: the place, the paragraphs around it, and the task. In a code
/// file the quotes are code, and the task asks for code that fits the code and the conventions of
/// the file, in place of the task of a document (NOTE-44).
pub(super) fn say_context(
    rel: &str,
    lines: &[&str],
    (lo, hi): (usize, usize),
    selection: Option<&str>,
    code: bool,
) -> String {
    let w = if code { &CODE } else { &DOCUMENT };
    match selection {
        None => {
            let here = paragraph(lines, lo);
            let end = here.map_or(lo, |(_, e)| e);
            let above = here.or_else(|| paragraph_before(lines, lo));
            let unit = w.unit;
            format!(
                "The {unit} above the mark:\n{}The {unit} below the mark:\n{}{}",
                quote(lines, above),
                quote(lines, paragraph_after(lines, end)),
                (w.tasks[0])(rel)
            )
        }
        Some(sel) => {
            let start = paragraph(lines, lo).map_or(lo, |(s, _)| s);
            let end = paragraph(lines, hi).map_or(hi, |(_, e)| e);
            let selected: String = sel.lines().map(|l| format!("> {l}\n")).collect();
            let [around, before, after] = w.around;
            format!(
                "The user selected this {} in {rel}, about lines {}–{}:\n{selected}{around}:\n{}{before}:\n{}{after}:\n{}{}",
                w.selected,
                lo + 1,
                hi + 1,
                quote(lines, Some((start, end))),
                quote(lines, paragraph_before(lines, start)),
                quote(lines, paragraph_after(lines, end)),
                (w.tasks[1])(rel),
            )
        }
    }
}

/// The context of the chip: the context of the place, and the line that names the question as the
/// idea of the user.
pub(super) fn with_the_idea(ctx: &str) -> String {
    format!("{}\nThe idea of the user is the question.", ctx.trim_end())
}

#[cfg(test)]
#[path = "say_text_tests.rs"]
mod tests;
