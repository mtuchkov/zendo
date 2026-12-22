//! "Here is what I want to say": `ctrl-shift-s` marks a place in the note with an arrow, and the chat asks
//! the agent to turn the idea of the user into text that connects with the paragraphs around it.
//! With a selection, the agent writes the selection again.
use super::{App, Commands, Focus, Pass, Say, cursor_map};
use crate::core::app::{ComposerMsg, chat, events, files_apply, fit, info, selection, side_info};
use crate::core::editor::read;
use crate::core::{agent, docs, editor, ui};
use crate::text::code;

/// The question when the user sends the chip of say here alone.
pub const SAY_HERE: &str =
    "Write here what fits between the paragraph above and the paragraph below.";
pub const SAY_DIFFERENTLY: &str = "Write the selected text again, clearer and shorter.";

/// The question of the chip sent alone in a code file.
const SAY_HERE_CODE: &str =
    "Write here the code that fits between the code above and the code below.";
const SAY_DIFFERENTLY_CODE: &str = "Write the selected code again, clearer and simpler.";

/// The question of the chip sent alone: about text in a note, about code in a code file (NOTE-33,
/// NOTE-44).
fn default_question(rewrite: bool, code: bool) -> &'static str {
    match (rewrite, code) {
        (false, false) => SAY_HERE,
        (true, false) => SAY_DIFFERENTLY,
        (false, true) => SAY_HERE_CODE,
        (true, true) => SAY_DIFFERENTLY_CODE,
    }
}

/// The chip of say here: what the agent does, and the line of the mark, as `write here :386`.
fn say_label(rewrite: bool, line: usize) -> String {
    format!(
        "{} :{}",
        if rewrite {
            "rewrite this"
        } else {
            "write here"
        },
        line + 1
    )
}

fn blank(lines: &[&str], i: usize) -> bool {
    lines.get(i).is_none_or(|l| l.trim().is_empty())
}

/// The paragraph at line `i`: its first and last line. `None` on a blank line.
pub fn paragraph(lines: &[&str], i: usize) -> Option<(usize, usize)> {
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
fn cursor_place(rel: &str, (line, col): (usize, usize)) -> String {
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
fn say_context(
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
fn with_the_idea(ctx: &str) -> String {
    format!("{}\nThe idea of the user is the question.", ctx.trim_end())
}

/// The mark (line, char), the first and last selected line, the selected text, and the source lines.
type Place = ((usize, usize), (usize, usize), Option<String>, Vec<String>);

/// `ctrl-shift-s` in read mode or write mode: the arrow, the context, and the chat with the
/// start of the sentence.
pub(crate) fn start_say(app: &mut App, cmds: &mut Commands) {
    let Some(path) = super::info::active_doc(app, Pass::Front).cloned() else {
        return info::flash(app, "open a note first");
    };
    let (mark, range, picked, lines) = if app.docs.writing() {
        say_in_editor(app)
    } else {
        say_in_read(app)
    };
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    let rel = info::rel(app, &path);
    let code = code::is_code(&path);
    let ctx = format!(
        "{}\n{}",
        cursor_place(&rel, mark),
        say_context(&rel, &refs, range, picked.as_deref(), code)
    );
    let rewrite = picked.is_some();
    files_apply::docs_msg(app, cmds, docs::Msg::Reader(read::Msg::Unselect));
    chat::open_panel(app, cmds);
    let key = info::key(app);
    files_apply::docs_msg(
        app,
        cmds,
        docs::Msg::Editor(editor::Msg::StartSay(Say {
            path,
            line: mark.0,
            col: mark.1,
            key,
            rewrite,
        })),
    );
    events::agent_msg(
        app,
        cmds,
        agent::Msg::input(
            side_info::input_slot(app),
            ComposerMsg::Default {
                question: default_question(rewrite, code).to_string(),
                about: if rewrite { "the selection" } else { "the mark" },
            },
        ),
    );
    events::agent_msg(
        app,
        cmds,
        agent::Msg::input(side_info::input_slot(app), ComposerMsg::Clear),
    );
    // The chip brings the place and the task; the user writes the idea after it.
    super::chat::label_of(super::chat::input(
        app,
        cmds,
        ComposerMsg::AddChip {
            base: say_label(rewrite, mark.0),
            context: Some(with_the_idea(&ctx)),
            attach: None,
            at_end: false,
        },
    ));
    // The float keeps the keys, and the screen behind its focus (FLOAT-3, FLOAT-10).
    if !app.docs.float_open() {
        app.focus = Focus::Claude;
    }
}

/// The mark, the source lines around it, the selected text, and the source: from the read cursor.
fn say_in_read(app: &App) -> Place {
    let lines = info::note_facts(app)
        .map(|note| ui::doc_lines(app, Pass::Front, &note).into_owned())
        .unwrap_or_default();
    let refs: Vec<&str> = lines.iter().map(String::as_str).collect();
    let shown = fit::shown(app, Pass::Front);
    let to_src = |p| {
        cursor_map::shown_to_source_in(
            &shown.text,
            &shown.rows,
            (&shown.code, &shown.note),
            &refs,
            p,
        )
    };
    let (start, end) = match selection::read_selection(app) {
        Some((a, b)) => (to_src(a), to_src(b)),
        None => {
            let p = to_src(app.docs.read_cursor());
            (p, p)
        }
    };
    let picked = selection::read_selection(app).map(|_| selection::selection_text(app));
    (start, (start.0, end.0), picked, lines)
}

/// The same from the editor in write mode.
fn say_in_editor(app: &App) -> Place {
    let lines = app.docs.edit_lines().to_vec();
    match app.docs.edit_selection() {
        Some((a, b)) => (a, (a.0, b.0), app.docs.edit_selected_text(), lines),
        None => {
            let (row, col) = app.docs.edit_cursor();
            ((row, col), (row, row), None, lines)
        }
    }
}

#[cfg(test)]
#[path = "say_tests.rs"]
mod tests;
