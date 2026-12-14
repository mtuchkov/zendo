//! The hover in code (docs/zendo/panes/code-hover.md, ADR 0037): a pause of the mouse pointer on a
//! name, or the action `code.hover`, asks the server of the file for the type and the documentation
//! of the name, with a ticket; the answer shows over the code while the pointer stays on the name
//! or on the hover (NAV-11 to NAV-16). The core keeps the timer of the pause (`core::nav::hover`).
//!
//! What closes the hover: the pointer off the name and the hover, any key (`esc` in the note pane
//! does nothing else then), a click outside it, the wheel over the code, the loss of the focus of
//! the window, and a change of the tab, the mode, the scroll, the text or the focus (NAV-14). The
//! pointer on the hover keeps it: the wheel scrolls it, and a drag selects its text, which the
//! release copies as each mouse selection (NAV-13). A move while the window has no focus counts
//! for nothing.
use super::{
    Answer, App, Commands, Focus, Instant, KeyCode, KeyEvent, Kind, NavMsg, NavOut, Pane, Pass,
    Pointed, PointerMsg, Region, Spot, Target, Want, reader_at, served, spot, text, write_place,
    writes_code,
};
use crate::core::app::write_rows::cursor_span;
use crate::core::nav::hover::{Here, Msg, Name, Out, Shown};
#[path = "code_hover_lay.rs"]
mod lay;

/// The hover applies: the note pane has the focus and shows a file whose server runs, with no
/// float and no overlay over it, no session on the full screen, and no other version of the file
/// that a held key shows: the server has the text of the session (NAV-11, FILES-45).
fn applies(app: &App) -> bool {
    let plain = app.overlays.top().is_none()
        && app.agent.cli().view().is_none()
        && app.docs.library_view().peek.is_none();
    plain && app.focus == Focus::Note && served(app)
}

/// Where the user is: the names on the screen stay where they are while it stays (NAV-14). The
/// version of the text counts in read mode too: a reload of the file moves its names.
fn here(app: &App) -> Here {
    let spot = Spot {
        version: Some(app.docs.writer().editor().version()),
        ..spot(app)
    };
    Here {
        spot,
        scroll: app.docs.writer().view().scroll(),
        width: crate::core::app::fit::text_width(app),
    }
}

/// A message of the hover, through navigation, which holds it.
fn update(app: &mut App, msg: Msg) -> Out {
    match app.nav.update(NavMsg::Hover(msg)) {
        NavOut::Hover(out) => out,
        _ => Out::Done,
    }
}

/// A message of the hover; a request that waits and is not wanted any more ends at its server.
fn hover_msg(app: &mut App, cmds: &mut Commands, msg: Msg) -> Out {
    let out = update(app, msg);
    if matches!(out, Out::Cancelled | Out::Closed { cancelled: true }) {
        crate::core::app::lsp::cancel(app, cmds, Want::Hover);
    }
    out
}

/// The hover that shows, as the view of navigation gives it (NAV-11, VIEW-1).
pub fn shown(app: &App) -> Option<&Shown> {
    app.nav.view(text(app)).hover
}

/// The time at which the pause of the pointer is over (NAV-11).
pub(crate) fn due_at(app: &App) -> Option<Instant> {
    app.nav.hover().due_at()
}

/// The pointer moved: onto a name, off it, or onto the hover (NAV-11, NAV-14, NAV-16).
pub(crate) fn moved(app: &mut App, cmds: &mut Commands, p: &Pointed) {
    // A terminal may tell the moves over a window with no focus: they count for nothing, and the
    // loss of the focus closed the hover already.
    if !app.attention.focused() {
        return;
    }
    let over = p.on(&Target::Hover);
    let text = matches!(p.region(), Some((Region::Note, _)));
    // A move off the text with nothing to follow costs nothing.
    if app.nav.hover().idle() && !(over || text) {
        return;
    }
    let applies = applies(app);
    if !applies && app.nav.hover().idle() {
        return;
    }
    let on = if applies { pointed(app, p) } else { None };
    hover_msg(
        app,
        cmds,
        Msg::Moved {
            on,
            over,
            now: app.now.instant,
            at: here(app),
        },
    );
}

/// The chars `from..to` of the name under the char `column` of `text`: a run of letters, digits and
/// `_`, or the one char that is no space; none on a space or past the end of the line (NAV-11).
pub(crate) fn word_at(text: &str, column: usize) -> Option<(usize, usize)> {
    let chars: Vec<char> = text.chars().collect();
    let c = *chars.get(column).filter(|c| !c.is_whitespace())?;
    let word = |c: &char| c.is_alphanumeric() || *c == '_';
    Some(match word(&c) {
        true => (
            column - chars[..column].iter().rev().take_while(|c| word(c)).count(),
            column + chars[column..].iter().take_while(|c| word(c)).count(),
        ),
        false => (column, column + 1),
    })
}

/// The name under the char `column` of the source line `line`, whose text is `text`, at the row
/// `row` and the cell `x`: it starts on the screen where its first char is (NAV-11).
fn name_of(text: &str, line: usize, column: usize, row: usize, x: u16) -> Option<Name> {
    let (from, to) = word_at(text, column)?;
    let before: usize = text
        .chars()
        .skip(from)
        .take(column - from)
        .map(crate::text::editor::char_width)
        .sum();
    Some(Name {
        line,
        from,
        to,
        row,
        x: x.saturating_sub(before as u16),
    })
}

/// The name under the pointer in the text of the note pane, and the char of its line there.
fn pointed(app: &App, p: &Pointed) -> Option<(Name, usize)> {
    let (Region::Note, at) = p.region()? else {
        return None;
    };
    let (x, y) = (usize::from(at.x), usize::from(at.y));
    let row = app.docs.writer().view().scroll() + y;
    let (line, column, text) = if writes_code(app) {
        write_place(app, x, y).map(|(line, column)| {
            (
                line,
                column,
                app.docs
                    .writer()
                    .editor()
                    .lines
                    .get(line)
                    .cloned()
                    .unwrap_or_default(),
            )
        })?
    } else {
        read_place(app, row, x)?
    };
    name_of(&text, line, column, row, at.x).map(|name| (name, column))
}

/// The source line, the char and the text of the line under the cell `x` of the row `row` of read
/// mode. None while the rows of the model are of another text.
fn read_place(app: &App, row: usize, x: usize) -> Option<(usize, usize, String)> {
    let note = crate::core::app::info::note(app)?;
    let src = crate::core::ui::doc_lines(app, Pass::Front, note);
    let shown = crate::core::app::fit::shown(app, Pass::Front);
    if src.is_empty() || shown.rows.len() != src.len() {
        return None;
    }
    let i = crate::text::select::char_at(shown.text.get(row)?, x)?;
    let (line, column) = crate::core::app::cursor_map::shown_to_source_in(
        &shown.text,
        &shown.rows,
        (&shown.code, &shown.note),
        &src[..],
        (row, i),
    );
    Some((line, column, src.get(line)?.clone()))
}

/// `code.hover`: the hover of the name under the cursor (NAV-12). On a space, nothing.
pub(crate) fn run(app: &mut App, cmds: &mut Commands, pane: Pane) {
    let found = if pane == Pane::Write {
        write_cursor(app)
    } else {
        read_cursor(app)
    };
    if let Some((name, place)) = found {
        ask(app, cmds, name, place, false);
    }
}

/// The name under the read cursor, and the line and the char of the cursor.
fn read_cursor(app: &App) -> Option<(Name, (usize, usize))> {
    let (_, text, line, column) = reader_at(app)?;
    let (row, i) = app.docs.writer().view().cursor();
    let shown = crate::core::app::fit::shown(app, Pass::Front);
    let x: usize = shown
        .text
        .get(row)?
        .chars()
        .take(i)
        .map(crate::text::editor::char_width)
        .sum();
    name_of(&text, line, column, row, x as u16).map(|name| (name, (line, column)))
}

/// The name under the cursor of write mode, and the line and the char of the cursor.
fn write_cursor(app: &App) -> Option<(Name, (usize, usize))> {
    let e = app.docs.writer().editor();
    let plan = crate::core::app::fit::written(app, Pass::Front);
    let span = &plan.shown.spans[cursor_span(&plan.shown.spans, (e.row, e.col))?];
    name_of(
        e.lines.get(e.row)?,
        e.row,
        e.col,
        span.row,
        span.x_of((e.row, e.col)) as u16,
    )
    .map(|name| (name, (e.row, e.col)))
}

/// Ask the hover of `name` at the char `column` of the line `line`, while the server reads no
/// code: while it does, nothing shows (NAV-15).
fn ask(
    app: &mut App,
    cmds: &mut Commands,
    name: Name,
    (line, column): (usize, usize),
    pointer: bool,
) {
    if crate::core::app::lsp::ready(app)
        && crate::core::app::lsp::send(app, cmds, Kind::Hover, line, column).is_some()
    {
        let at = here(app);
        update(app, Msg::Asked { name, pointer, at });
    }
}

/// The end of each step: the hover goes where the user left its place, and a pause that is over
/// asks its hover (NAV-11, NAV-14). A selection in a hover that went goes with it.
pub(crate) fn follow(app: &mut App, cmds: &mut Commands) {
    if app.nav.hover().busy() {
        go_on(app, cmds);
    }
    if app.nav.hover().shown().is_none() {
        crate::core::app::pointer::pointer_msg(app, cmds, PointerMsg::HoverChanged);
    }
}

/// The hover goes where it does not apply or the user left its place; a pause that is over asks.
fn go_on(app: &mut App, cmds: &mut Commands) {
    if !applies(app) {
        hover_msg(app, cmds, Msg::Close);
        return;
    }
    hover_msg(app, cmds, Msg::Follow(here(app)));
    if let Out::Ask(name, place) = update(app, Msg::Due(app.now.instant)) {
        ask(app, cmds, name, place, true);
    }
}

/// The answer of the server: its markdown shows where it was asked; nothing, or an error, shows
/// nothing and says nothing (NAV-15, NAV-16).
pub(crate) fn answered(app: &mut App, answer: Answer) {
    let at = here(app);
    let laid = match answer {
        Answer::Hover(Some(text)) => lay::lay(
            &text,
            &lang(app),
            crate::core::ui::code_hover::text_size(at.width as u16, 0).0,
        ),
        _ => None,
    };
    update(app, Msg::Answer(laid, at));
}

/// The extension of the document of the note pane: the language of the code of its hover.
fn lang(app: &App) -> String {
    let path = app.docs.library_view().current;
    path.and_then(|p| p.extension())
        .map(|e| e.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// A key closes the hover; `esc` does nothing else while a hover shows (NAV-14). True when the key
/// is done.
pub(crate) fn key(app: &mut App, cmds: &mut Commands, k: &KeyEvent) -> bool {
    if k.kind == ratatui::crossterm::event::KeyEventKind::Release {
        return false;
    }
    let closed = matches!(hover_msg(app, cmds, Msg::Close), Out::Closed { .. });
    closed && k.code == KeyCode::Esc && k.modifiers.is_empty() && app.focus == Focus::Note
}

/// The terminal window lost the focus: the hover goes, and the pause is spent (NAV-14).
pub(crate) fn focus(app: &mut App, cmds: &mut Commands, focused: bool) {
    if !focused {
        hover_msg(app, cmds, Msg::Close);
    }
}

/// A press of a button outside the hover closes it (NAV-14).
pub(crate) fn pressed(app: &mut App, cmds: &mut Commands, p: &Pointed) {
    if !p.on(&Target::Hover) {
        hover_msg(app, cmds, Msg::Close);
    }
}

/// The wheel: over the hover that shows it scrolls the hover, by `n` rows up or down (NAV-13);
/// over the note pane it closes the hover, and the code scrolls (NAV-14). True when the hover took
/// it.
pub(crate) fn wheel(app: &mut App, cmds: &mut Commands, p: &Pointed, up: bool, n: usize) -> bool {
    if let Some(at) = p.under.iter().find(|u| u.target == Target::Hover) {
        let (_, height) = crate::core::ui::code_hover::text_size(at.width, at.height);
        if update(
            app,
            Msg::Scroll(if up { -(n as isize) } else { n as isize }, height),
        ) == Out::Scrolled
        {
            // A selection in the hover holds cells, whose text the scroll changes.
            crate::core::app::pointer::pointer_msg(app, cmds, PointerMsg::HoverChanged);
            return true;
        }
    }
    if p.on(&Target::Pane(Focus::Note)) {
        hover_msg(app, cmds, Msg::Close);
    }
    false
}

#[cfg(test)]
#[path = "code_hover_tests.rs"]
mod tests;
