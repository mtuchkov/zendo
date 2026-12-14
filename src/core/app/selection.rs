//! The selection in read mode, and what it gives the chat.
use super::{App, Cmd, Commands, Focus, KeyEvent, KeyModifiers, Mode, Pass, Pointed, PointerContext, PointerMsg, Region, Selection, ViewMsg, chips};
use crate::docs::search::NEW_LINE;

/// The selection in read mode, start before end, both ends in it: ((row, col), (row, col)).
pub fn read_selection(app: &App) -> Option<((usize, usize), (usize, usize))> {
    app.docs.writer().view().selection()
}

/// The selected rows; without a selection, the paragraph under the cursor.
pub fn selection_rows(app: &App) -> (usize, usize) {
    let shown = crate::core::app::fit::shown(app, Pass::Front);
    app.docs.writer().view().selection_rows(&shown.text, &shown.note)
}

/// The text of the selection, or of the paragraph under the cursor, with no text of an
/// annotation (DOC-19).
pub(crate) fn selection_text(app: &App) -> String {
    let shown = crate::core::app::fit::shown(app, Pass::Front);
    app.docs.writer().view().selection_text(&shown.text, &shown.note)
}

/// The selection as a query of the find panel: each new line of the source as `⏎`; in read
/// mode, a row that wraps the line before joins with a space (FIND-19).
pub(crate) fn find_seed(app: &App) -> String {
    let text = match app.docs.writer().mode() {
        _ if app.picker.open() => String::new(),
        Mode::Write => app.docs.writer().editor().selected_text().unwrap_or_default(),
        Mode::Read if app.docs.writer().view().table(&crate::core::app::fit::shown(app, Pass::Front).text).is_some() => selection_text(app),
        Mode::Read => read_seed(app),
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
/// selects text, and whether a click on the note opens a link (PANES-50, LINK-1, NAV-1).
pub(crate) fn pointer_context(app: &App) -> PointerContext {
    let transcript = app.agent.view().transcript().selection().is_some_and(|(from, to)| from != to);
    let note = crate::core::app::info::reads(app, Pass::Front) || crate::core::app::code_nav::writes_code(app);
    PointerContext { transcript, note }
}

/// A drag moves a pane edge in the grab, else the end of the selection, until the button is up.
pub(crate) fn drag_selection(app: &mut App, cmds: &mut Commands, p: &Pointed) {
    crate::core::app::pointer::pointer_msg(app, cmds, PointerMsg::Drag { moved: p.moved, mods: p.mods });
}

/// The selected text of the transcript, or the message under its cursor: the rows of the
/// selection get the counts of their render first.
pub(crate) fn transcript_text(app: &mut App) -> String {
    app.agent.update(crate::core::agent::Msg::View(ViewMsg::SettleSelection), app.now.instant);
    app.agent.view().transcript().text(&app.agent.view().rows(app.agent.threads()))
}

/// The button is up: a pane edge stays, a click with ctrl opens its link, and a selection is
/// final (PANES-10, LINK-1, PANES-43).
pub(crate) fn end_selection(app: &mut App, cmds: &mut Commands, mods: KeyModifiers) {
    let ctx = pointer_context(app);
    crate::core::app::pointer::pointer_msg(app, cmds, PointerMsg::Release { mods, ctx });
}

/// The selection is final: it goes to the clipboard, or with alt to the chat.
pub(crate) fn released(app: &mut App, cmds: &mut Commands, sel: Selection, rows: bool) {
    let (region, to_chat) = (sel.region, sel.chat);
    crate::core::app::count::count_selection(app, cmds, region, to_chat);
    let chat = Some(sel).filter(|_| to_chat);
    // A selection in the transcript is of its rows, which the model has (PANES-50); the
    // text of each other selection is what the last frame shows in its cells.
    if rows {
        let text = transcript_text(app);
        selected(app, cmds, text, chat, true);
    } else {
        // A selection in a rendered comment copies its source, with its marks (FILES-123).
        let cells = crate::core::app::code_nav::comments::ScreenCells { note: region == Region::Note, origin: (sel.rect.x, sel.rect.y), anchor: sel.anchor, head: sel.head };
        match crate::core::app::code_nav::comments::screen_source(app, cells).filter(|_| !to_chat) {
            Some(text) => selected(app, cmds, text, None, false),
            None => {
                crate::core::app::pointer::pointer_msg(app, cmds, PointerMsg::ReadScreen);
            }
        }
    }
    if region != Region::Panel {
        crate::core::app::work::interact(app, cmds, 2);
    }
}

/// The text of a mouse selection came: with alt it goes to the chat input as a chip, with the
/// selection that it is of (PANES-44), else to the clipboard. `rows`: the selection is of rows of
/// the transcript.
pub(crate) fn selected(app: &mut App, cmds: &mut Commands, text: String, chat: Option<Selection>, rows: bool) {
    if let Some(s) = chat {
        mouse_to_chat(app, cmds, text, s);
    } else if rows || !text.is_empty() {
        cmds.copy(text);
    }
}

/// The text that a step put on the clipboard goes to the runtime as a command, and the
/// status bar says so.
pub(crate) fn clip_out(app: &mut App, cmds: &mut Commands) {
    let Some(text) = cmds.clip.take() else { return };
    cmds.push(Cmd::Copy(text.clone()));
    let n = text.chars().count();
    crate::core::app::pointer::pointer_msg(app, cmds, PointerMsg::Copied(text));
    crate::core::app::info::flash(app, format!("copied {n} character{}", if n == 1 { "" } else { "s" }));
}

/// Alt and a drag of the mouse: the text goes to the chat input as a chip, with where it comes
/// from, and the focus goes to the input (PANES-44).
fn mouse_to_chat(app: &mut App, cmds: &mut Commands, text: String, s: Selection) {
    crate::core::app::pointer::pointer_msg(app, cmds, PointerMsg::Clear);
    if text.trim().is_empty() {
        return crate::core::app::info::flash(app, "nothing to add here");
    }
    let quoted: String = text.lines().map(|l| format!("> {l}\n")).collect();
    let rel = |a: &App, p: Option<&std::path::PathBuf>| p.map(|p| crate::core::app::info::rel(a, p)).unwrap_or_default();
    let ctx = match s.region {
        Region::Note if super::info::reads(app, Pass::Front) => {
            let row = |y: u16| app.docs.writer().view().scroll() + y.saturating_sub(s.rect.y) as usize;
            read_context(app, &text, row(s.anchor.1.min(s.head.1)), row(s.anchor.1.max(s.head.1)))
        }
        Region::Note => format!("Selected text from {}:\n{quoted}", rel(app, app.docs.writer().path())),
        Region::Delta => format!("Selected text from the delta:\n{quoted}"),
        Region::Hover => format!("Selected text from the hover of a name in {}:\n{quoted}", rel(app, app.docs.writer().path())),
        Region::Panel if app.agent.cli().pane().is_some() => format!("Text from the terminal:\n{quoted}"),
        Region::Panel => format!("Text from this chat:\n{quoted}"),
    };
    let label = super::chat::label_of(super::chat::input(app, cmds, crate::core::app::ComposerMsg::AddChip { base: chips::text_label(&text), context: Some(ctx), attach: None, at_end: true }));
    crate::core::app::chat::open_panel(app, cmds);
    if app.agent.view().shown() && app.docs.writer().float().is_none() {
        app.focus = Focus::Claude;
        crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::View(crate::core::app::ViewMsg::Focus(false)));
    }
    crate::core::app::info::flash(app, format!("{} is in the chat", label.trim_matches([chips::OPEN, chips::CLOSE])));
}

/// `a`: ask Claude about the selection, or the paragraph under the cursor.
pub fn ask_about_selection(app: &mut App, cmds: &mut Commands) {
    let Some(ctx) = selection_context(app) else {
        crate::core::app::info::flash(app, "nothing to ask about here");
        return;
    };
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Input { session: crate::core::app::side_info::input_slot(app), msg: crate::core::app::ComposerMsg::Context(ctx) });
    crate::core::app::events::agent_msg(app, cmds, crate::core::agent::Msg::Input { session: crate::core::app::side_info::input_slot(app), msg: crate::core::app::ComposerMsg::Default { question: "Look at the selected text: what is unclear, missing or wrong?".into(), about: "the selection" } });
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::editor::read::Msg::Unselect));
    crate::core::app::chat::open_panel(app, cmds);
}

/// `+`: add the selection to the chat input as a `[selection]` chip; the focus stays here.
pub fn add_to_chat(app: &mut App, cmds: &mut Commands) {
    let Some(ctx) = selection_context(app) else {
        crate::core::app::info::flash(app, "nothing to add here");
        return;
    };
    let base = chips::text_label(&selection_text(app));
    let label = super::chat::label_of(super::chat::input(app, cmds, crate::core::app::ComposerMsg::AddChip { base, context: Some(ctx), attach: None, at_end: true }));
    crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::editor::read::Msg::Unselect));
    let back = app.focus;
    crate::core::app::chat::open_panel(app, cmds);
    if app.agent.view().shown() {
        app.focus = back;
        crate::core::app::info::flash(app, format!("{label} is in the chat"));
    }
}

pub fn copy_selection(app: &mut App, cmds: &mut Commands) {
    // A selection in a rendered comment, or its line under the cursor, copies its source, with its
    // marks (FILES-123).
    let cursor = app.docs.writer().view().cursor();
    let (a, b) = read_selection(app).unwrap_or((cursor, cursor));
    let source = crate::core::app::code_nav::comments::source_of(app, a, b);
    let text = source.unwrap_or_else(|| selection_text(app));
    if !text.is_empty() {
        cmds.copy(text);
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Reader(crate::core::editor::read::Msg::Unselect));
    }
}

/// Write mode: the selection, or the line of the cursor, goes to the chat as a chip.
pub(crate) fn add_line_to_chat(app: &mut App, cmds: &mut Commands) {
    let e = app.docs.writer().editor();
    let ((lo, _), (hi, _)) = e.selection().unwrap_or(((e.row, 0), (e.row, 0)));
    let text = e.selected_text().unwrap_or_else(|| e.lines[e.row].clone());
    if text.trim().is_empty() {
        return crate::core::app::info::flash(app, "nothing to add here");
    }
    let rel = app.docs.writer().path().map(|p| crate::core::app::info::rel(app, p)).unwrap_or_default();
    let quoted: String = text.lines().map(|l| format!("> {l}\n")).collect();
    let ctx = format!("Selected text from {rel} (about lines {}–{}):\n{quoted}", lo + 1, hi + 1);
    let label = super::chat::label_of(super::chat::input(app, cmds, crate::core::app::ComposerMsg::AddChip { base: chips::text_label(&text), context: Some(ctx), attach: None, at_end: true }));
    let back = app.focus;
    crate::core::app::chat::open_panel(app, cmds);
    if app.agent.view().shown() {
        app.focus = back;
        crate::core::app::info::flash(app, format!("{} is in the chat", label.trim_matches([chips::OPEN, chips::CLOSE])));
    }
}

/// While text is selected in the note in write mode or in the chat input, the keys of
/// `[selection]` come first: `c` copies and `x` cuts (PANES-37). True when the key did that.
pub(crate) fn selection_key(app: &mut App, cmds: &mut Commands, pane: crate::keys::Pane, k: &KeyEvent) -> bool {
    use crate::keys::Pane;
    use crate::keys::SelectedAct;
    let Some(act) = app.keys.get::<SelectedAct>(k) else { return false };
    let cut = act == SelectedAct::Cut;
    let text = match pane {
        Pane::Write => {
            let outs = crate::core::app::docs_calls::docs_update(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Selected { cut }));
            outs.into_iter().find_map(|o| if let crate::core::docs::Out::Editor(crate::core::editor::Out::Copy(t)) = o { Some(t) } else { None })
        }
        Pane::Chat => super::chat::input(app, cmds, crate::core::app::ComposerMsg::Selected { cut }).into_iter().find_map(|o| if let crate::core::app::ComposerOut::Copied(t) = o { Some(t) } else { None }),
        _ => None,
    };
    let Some(text) = text else { return false };
    cmds.copy(text);
    if pane == Pane::Write && cut {
        crate::core::app::files_apply::docs_msg(app, cmds, crate::core::docs::Msg::Editor(crate::core::editor::Msg::Touch(app.now.instant)));
    }
    crate::core::app::count::did(app, cmds, Pane::Selected, act.name());
    true
}

/// The selected rows of read mode: a new line before a row that starts a source line.
fn read_seed(app: &App) -> String {
    let shown = crate::core::app::fit::shown(app, Pass::Front);
    let Some(parts) = app.docs.writer().view().selected_text(&shown.text, &shown.note) else { return String::new() };
    let starts: std::collections::HashSet<usize> = shown.rows.iter().copied().collect();
    let sep = |r: usize| if starts.contains(&r) { "\n" } else { " " };
    parts.into_iter().enumerate().fold(String::new(), |s, (i, (r, p))| if i == 0 { p } else { s + sep(r) + &p })
}

/// `text` from rows `a` to `b` of read mode, quoted with its file and source lines.
fn read_context(app: &App, text: &str, a: usize, b: usize) -> String {
    // Source lines of the selection, 1-based, for Claude to find them in the file.
    // Lines that share a row (a paragraph, or a skipped title and blank line): take the first
    // line with text that is not the title.
    let src = crate::core::app::info::note(app).map(|note| crate::core::ui::doc_lines(app, Pass::Front, note).into_owned()).unwrap_or_default();
    let text_at = |i: usize| src.get(i).is_some_and(|l| !(l.trim().is_empty() || (i == 0 && l.starts_with("# "))));
    let shown = crate::core::app::fit::shown(app, Pass::Front);
    let lo = shown.rows.iter().rposition(|r| *r <= a).unwrap_or(0);
    let row = shown.rows.get(lo).copied().unwrap_or(0);
    let lo = (0..shown.rows.len()).find(|i| shown.rows[*i] == row && text_at(*i)).unwrap_or(lo);
    let hi = shown.rows.iter().rposition(|r| *r <= b).unwrap_or(lo);
    let rel = app.docs.library_view().current.map(|p| crate::core::app::info::rel(app, p)).unwrap_or_default();
    let quoted: String = text.lines().map(|l| format!("> {l}\n")).collect();
    format!("Selected text from {rel} (about lines {}–{}):\n{quoted}", lo + 1, hi + 1)
}
