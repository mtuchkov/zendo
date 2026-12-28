//! The selection in read mode, and what it gives the chat.
use super::{
    App, Commands, KeyModifiers, Pass, Pointed, PointerContext, PointerMsg, Region, Selection,
    chips,
};
use crate::core::app::code_nav::comments;
use crate::core::app::code_nav::comments::ScreenCells;
use crate::core::app::shown;
use crate::core::app::{
    chat, code_nav, count, events, files_apply, fit, info, pointer, side_info, work,
};
use crate::core::{agent, docs, ui};
use crate::text::find_member::NEW_LINE;
use std::path::PathBuf;

/// The selection in read mode, start before end, both ends in it: ((row, col), (row, col)).
pub fn read_selection(app: &App) -> Option<((usize, usize), (usize, usize))> {
    app.docs.read_selection()
}

/// The selected rows; without a selection, the paragraph under the cursor.
pub fn selection_rows(app: &App) -> (usize, usize) {
    app.docs
        .read_selection_rows(fit::shown_key(app, Pass::Front))
}

/// The text of the selection, or of the paragraph under the cursor, with no text of an
/// annotation (DOC-19).
pub(in crate::core) fn selection_text(app: &App) -> String {
    app.docs
        .read_selection_text(fit::shown_key(app, Pass::Front))
}

/// The selection as a query of the find panel: each new line of the source as `⏎`; in read
/// mode, a row that wraps the line before joins with a space (FIND-19).
pub(in crate::core) fn find_seed(app: &App) -> String {
    let in_table = || {
        app.docs
            .read_selects_in_table(fit::shown_key(app, Pass::Front))
    };
    let text = if app.look.open() {
        String::new()
    } else if app.docs.writing() {
        app.docs.edit_selected_text().unwrap_or_default()
    } else if in_table() {
        selection_text(app)
    } else {
        read_seed(app)
    };
    text.trim().replace('\n', &NEW_LINE.to_string())
}

/// The selection, or the paragraph under the cursor, quoted with its file and source lines.
fn selection_context(app: &App) -> Option<String> {
    let text = selection_text(app);
    if text.is_empty() {
        return None;
    }
    let (a, b) = selection_rows(app);
    Some(read_context(app, &text, a, b))
}

/// What the root knows of a release that the pointer does not see: whether the transcript
/// selects text, whether a click on the note opens a link, and whether a drag straight past the
/// edge holds the text of a cell (PANES-50, LINK-1, NAV-1, PANES-41).
pub(in crate::core) fn pointer_context(app: &App) -> PointerContext {
    let transcript = app.agent.transcript_selects();
    let note = info::reads(app, Pass::Front) || code_nav::writes_code(app);
    let straight = app
        .pointer
        .selection()
        .filter(|s| s.is_empty() && s.past().is_some());
    let cell =
        straight.is_some_and(|s| read_drag(app, &s, None).is_some_and(|(t, _)| !t.is_empty()));
    PointerContext {
        transcript,
        note,
        cell,
    }
}

/// A drag moves a pane edge in the grab, else the end of the selection, until the button is up.
pub(in crate::core) fn drag_selection(app: &mut App, cmds: &mut Commands, p: &Pointed) {
    pointer::pointer_msg(
        app,
        cmds,
        PointerMsg::Drag {
            moved: p.moved,
            mods: p.mods,
        },
    );
}

/// The selected text of the transcript, or the message under its cursor: the rows of the
/// selection get the counts of their render first.
pub(in crate::core) fn transcript_text(app: &mut App) -> String {
    shown::agent(app, agent::Msg::view_settle_selection());
    app.agent.transcript_text()
}

/// The button is up: a pane edge stays, a click with ctrl opens its link, and a selection is
/// final (PANES-10, LINK-1, PANES-43).
pub(in crate::core) fn end_selection(app: &mut App, cmds: &mut Commands, mods: KeyModifiers) {
    let ctx = pointer_context(app);
    pointer::pointer_msg(app, cmds, PointerMsg::Release { mods, ctx });
}

/// The selection is final: it goes to the clipboard, or with alt to the chat.
pub(in crate::core) fn released(app: &mut App, cmds: &mut Commands, sel: Selection, rows: bool) {
    let (region, to_chat) = (sel.region, sel.chat);
    count::count_selection(app, cmds, region, to_chat);
    let chat = to_chat.then_some(sel);
    // A selection in the transcript is of its rows, which the model has (PANES-50), and so is a
    // selection in the note in read mode, whose rows the wrap broke join as the source holds them
    // (PANES-70); the text of each other selection is what the last frame shows in its cells.
    if rows {
        let text = transcript_text(app);
        selected(app, cmds, text, chat, true);
    } else {
        // A selection in a rendered comment copies its source, with its marks (FILES-123).
        let cells = ScreenCells {
            note: region == Region::Note,
            origin: (sel.rect.x, sel.rect.y),
            anchor: sel.anchor,
            head: sel.head,
        };
        let source = comments::screen_source(app, cells).filter(|_| !to_chat);
        match source
            .map(|text| (text, None))
            .or_else(|| read_drag(app, &sel, chat))
        {
            Some((text, chat)) => selected(app, cmds, text, chat, false),
            None => {
                pointer::pointer_msg(app, cmds, PointerMsg::ReadScreen);
            }
        }
    }
    if region != Region::Panel {
        work::interact(app, cmds, 2);
    }
}

/// The text of a drag of the mouse in the note in read mode, which the docs group gives from the
/// rows of its model, with where it goes (`chat`, PANES-44, PANES-70); none in another region or
/// mode, and where the read view keeps no rows: the cells of the screen are the text then.
fn read_drag(
    app: &App,
    sel: &Selection,
    chat: Option<Selection>,
) -> Option<(String, Option<Selection>)> {
    if sel.region != Region::Note || !info::reads(app, Pass::Front) {
        return None;
    }
    let cell = |(x, y): (u16, u16)| {
        (
            usize::from(x.saturating_sub(sel.rect.x)),
            usize::from(y.saturating_sub(sel.rect.y)),
        )
    };
    let key = fit::shown_key(app, Pass::Front);
    let ends = (cell(sel.anchor), cell(sel.head));
    let past = sel.past().map(|(side, y)| (side, usize::from(y)));
    let text = app.docs.read_drag_text(key, ends, (sel.free, past))?;
    Some((text, chat))
}

/// The text of a mouse selection came: with alt it goes to the chat input as a chip, with the
/// selection that it is of (PANES-44), else to the clipboard. `rows`: the selection is of rows of
/// the transcript.
pub(in crate::core) fn selected(
    app: &mut App,
    cmds: &mut Commands,
    text: String,
    chat: Option<Selection>,
    rows: bool,
) {
    if let Some(s) = chat {
        mouse_to_chat(app, cmds, text, s);
    } else if rows || !text.is_empty() {
        cmds.copy(text);
    }
}

/// Alt and a drag of the mouse: the text goes to the chat input as a chip, with where it comes
/// from, and the focus goes to the input (PANES-44).
fn mouse_to_chat(app: &mut App, cmds: &mut Commands, text: String, s: Selection) {
    pointer::pointer_msg(app, cmds, PointerMsg::Clear);
    if text.trim().is_empty() {
        return info::flash(app, "nothing to add here");
    }
    let quoted: String = text.lines().map(|l| format!("> {l}\n")).collect();
    let rel = |a: &App, p: Option<&PathBuf>| p.map(|p| info::rel(a, p)).unwrap_or_default();
    let ctx = match s.region {
        Region::Note if super::info::reads(app, Pass::Front) => {
            let row = |y: u16| app.docs.read_scroll() + y.saturating_sub(s.rect.y) as usize;
            read_context(
                app,
                &text,
                row(s.anchor.1.min(s.head.1)),
                row(s.anchor.1.max(s.head.1)),
            )
        }
        Region::Note => format!(
            "Selected text from {}:\n{quoted}",
            rel(app, app.docs.edit_path())
        ),
        Region::Delta => format!("Selected text from the delta:\n{quoted}"),
        Region::Hover => format!(
            "Selected text from the hover of a name in {}:\n{quoted}",
            rel(app, app.docs.edit_path())
        ),
        Region::Panel if app.shown.agent.pane_slot.is_some() => {
            format!("Text from the terminal:\n{quoted}")
        }
        Region::Panel => format!("Text from this chat:\n{quoted}"),
    };
    let label = chat::add_text_chip(app, cmds, chips::text_label(&text), ctx);
    // The open of the chat moves the focus to its input, but not behind a float (FLOAT-3).
    chat::open_panel(app, cmds);
    info::flash(
        app,
        format!(
            "{} is in the chat",
            label.trim_matches([chips::OPEN, chips::CLOSE])
        ),
    );
}

/// `a`: ask Claude about the selection, or the paragraph under the cursor.
pub fn ask_about_selection(app: &mut App, cmds: &mut Commands) {
    let Some(ctx) = selection_context(app) else {
        info::flash(app, "nothing to ask about here");
        return;
    };
    events::agent_msg(
        app,
        cmds,
        agent::Msg::input_context(side_info::input_slot(app), ctx),
    );
    events::agent_msg(
        app,
        cmds,
        agent::Msg::input_default(
            side_info::input_slot(app),
            "Look at the selected text: what is unclear, missing or wrong?".into(),
            "the selection",
        ),
    );
    files_apply::docs_msg(app, cmds, docs::Msg::read_unselect());
    chat::open_panel(app, cmds);
}

/// `+`: add the selection to the chat input as a `[selection]` chip; the focus stays here.
pub fn add_to_chat(app: &mut App, cmds: &mut Commands) {
    let Some(ctx) = selection_context(app) else {
        info::flash(app, "nothing to add here");
        return;
    };
    let base = chips::text_label(&selection_text(app));
    let label = chat::add_text_chip(app, cmds, base, ctx);
    files_apply::docs_msg(app, cmds, docs::Msg::read_unselect());
    let back = app.focus;
    chat::open_panel(app, cmds);
    if app.shown.agent.chat {
        app.focus = back;
        info::flash(app, format!("{label} is in the chat"));
    }
}

pub fn copy_selection(app: &mut App, cmds: &mut Commands) {
    // A selection in a rendered comment, or its line under the cursor, copies its source, with its
    // marks (FILES-123).
    let cursor = app.docs.read_cursor();
    let (a, b) = read_selection(app).unwrap_or((cursor, cursor));
    let source = comments::source_of(app, a, b);
    let text = source.unwrap_or_else(|| selection_text(app));
    if !text.is_empty() {
        cmds.copy(text);
        files_apply::docs_msg(app, cmds, docs::Msg::read_unselect());
    }
}

/// Write mode: the selection, or the line of the cursor, goes to the chat as a chip.
pub(in crate::core) fn add_line_to_chat(app: &mut App, cmds: &mut Commands) {
    let row = app.docs.edit_cursor().0;
    let ((lo, _), (hi, _)) = app.docs.edit_selection().unwrap_or(((row, 0), (row, 0)));
    let text = app
        .docs
        .edit_selected_text()
        .unwrap_or_else(|| app.docs.edit_line(row).unwrap_or_default().to_string());
    if text.trim().is_empty() {
        return info::flash(app, "nothing to add here");
    }
    let rel = app
        .docs
        .edit_path()
        .map(|p| info::rel(app, p))
        .unwrap_or_default();
    let quoted: String = text.lines().map(|l| format!("> {l}\n")).collect();
    let ctx = format!(
        "Selected text from {rel} (about lines {}–{}):\n{quoted}",
        lo + 1,
        hi + 1
    );
    let label = chat::add_text_chip(app, cmds, chips::text_label(&text), ctx);
    let back = app.focus;
    chat::open_panel(app, cmds);
    if app.shown.agent.chat {
        app.focus = back;
        info::flash(
            app,
            format!(
                "{} is in the chat",
                label.trim_matches([chips::OPEN, chips::CLOSE])
            ),
        );
    }
}

/// The selected rows of read mode: a new line before a row that starts a source line.
fn read_seed(app: &App) -> String {
    app.docs.read_seed(fit::shown_key(app, Pass::Front))
}

/// `text` from rows `a` to `b` of read mode, quoted with its file and source lines.
fn read_context(app: &App, text: &str, a: usize, b: usize) -> String {
    // Source lines of the selection, 1-based, for Claude to find them in the file.
    // Lines that share a row (a paragraph, or a skipped title and blank line): take the first
    // line with text that is not the title.
    let src = info::note_facts(app)
        .map(|note| ui::doc_lines(app, &note).into_owned())
        .unwrap_or_default();
    let (lo, hi) = app
        .docs
        .read_source_lines(fit::shown_key(app, Pass::Front), &src, (a, b));
    let rel = app
        .docs
        .library_view()
        .current
        .map(|p| info::rel(app, p))
        .unwrap_or_default();
    let quoted: String = text.lines().map(|l| format!("> {l}\n")).collect();
    format!(
        "Selected text from {rel} (about lines {}–{}):\n{quoted}",
        lo + 1,
        hi + 1
    )
}

#[path = "selection_copy.rs"]
mod copy;
pub(in crate::core) use copy::{clip_out, copies_msg, selection_key};
