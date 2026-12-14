//! The occurrences of a name in code (docs/zendo/panes/code-occurrences.md, ADR 0037): when the
//! cursor rests on a name for 300 ms in a code file whose server is ready, in read mode or in
//! write mode, the server gives each occurrence of the name in its file, with a ticket; the view
//! gives each other occurrence a background, one for a read and one for a write, and changes no
//! text (NAV-28). The core keeps the time of the rest (`core::nav::occ`), from the time of the
//! messages. Nothing shows while the server reads the code, the cursor is on no name, or the
//! document, its text or the tab changed (NAV-31).
use super::{
    Answer, App, Commands, Focus, Instant, Kind, Mode, NavMsg, NavOut, Pass, Want, reader_at,
    served, text,
};
use crate::core::nav::occ::{At, Msg, Out, Seen};

/// The occurrences apply: the note pane has the focus and shows a file whose server runs, with no
/// float, no overlay and no session on the full screen over it, and no other version of the file
/// that a held key shows, as for the hover (NAV-11).
fn applies(app: &App) -> bool {
    let plain = app.overlays.top().is_none()
        && app.agent.cli().view().is_none()
        && app.docs.library_view().peek.is_none();
    plain
        && app.focus == Focus::Note
        && served(app)
        && matches!(app.docs.writer().mode(), Mode::Read | Mode::Write)
}

/// A message of the occurrences, through navigation, which holds them.
fn update(app: &mut App, msg: Msg) -> Out {
    match app.nav.update(NavMsg::Occ(msg)) {
        NavOut::Occ(out) => out,
        _ => Out::Done,
    }
}

/// The name under the cursor, in read mode or in write mode: a run of letters, digits and `_`, or
/// none (NAV-31). None outside: the place of the cursor is not known yet.
fn cursor_name(app: &App) -> Option<Option<At>> {
    let writer = app.docs.writer();
    let (doc, text, line, column) = match writer.mode() {
        Mode::Write => (
            writer.path()?.clone(),
            writer.editor().lines.get(writer.editor().row)?.clone(),
            writer.editor().row,
            writer.editor().col,
        ),
        _ => reader_at(app)?,
    };
    let word = |c: &char| c.is_alphanumeric() || *c == '_';
    let name = text
        .chars()
        .nth(column)
        .filter(word)
        .and_then(|_| super::hover::word_at(&text, column));
    Some(name.map(|(from, to)| At {
        doc,
        version: writer.editor().version(),
        line,
        from,
        to,
    }))
}

/// Where the cursor is: while it stays, the name under it stays. The key costs no layout: a new
/// width alone, which moves the rows of read mode under the cursor, looks for the name at the next
/// move of the cursor.
fn seen(app: &App) -> Option<Seen> {
    let writer = app.docs.writer();
    let write = writer.mode() == Mode::Write;
    let cursor = if write {
        (writer.editor().row, writer.editor().col)
    } else {
        writer.view().cursor()
    };
    Some((
        app.docs.library_view().current?.clone(),
        writer.editor().version(),
        write,
        cursor,
    ))
}

/// The end of each step: the occurrences follow the cursor, and a rest that is over asks the
/// server, while it is ready (NAV-28, NAV-31). The name under the cursor is looked for only when
/// the cursor moved or the text changed.
pub(crate) fn follow(app: &mut App, cmds: &mut Commands) {
    let seen = if applies(app) { seen(app) } else { None };
    let (now, ready) = (app.now.instant, crate::core::app::lsp::ready(app));
    let mut out = update(
        app,
        Msg::Seen {
            seen: seen.clone(),
            now,
            ready,
        },
    );
    if out == Out::Look {
        // A place that is not known yet is looked for again at the next step.
        let (seen, on) = cursor_name(app).map_or((None, None), |on| (seen, on));
        out = update(
            app,
            Msg::Looked {
                seen,
                on,
                now,
                ready,
            },
        );
    }
    match out {
        Out::Ask(at) => drop(crate::core::app::lsp::send(
            app,
            cmds,
            Kind::Highlights,
            at.line,
            at.from,
        )),
        Out::Cancelled => crate::core::app::lsp::cancel(app, cmds, Want::Occurrences),
        Out::Done | Out::Look => {}
    }
}

/// The time at which the rest of the cursor is over, while the server is ready (NAV-28).
pub(crate) fn due_at(app: &App) -> Option<Instant> {
    app.nav
        .occ()
        .due_at()
        .filter(|_| crate::core::app::lsp::ready(app))
}

/// The answer of the server: the occurrences of the name where the cursor rests.
pub(crate) fn answered(app: &mut App, answer: Answer) {
    let list = match answer {
        Answer::Occurrences(list) => list,
        _ => Vec::new(),
    };
    update(app, Msg::Answer(list));
}

/// Occurrences show: of the document of the note pane, in the text that they came for. Only the
/// tests read it, which wait for the marks before they look at the screen.
pub fn shows(app: &App) -> bool {
    !app.nav.view(text(app)).marks.is_empty()
}

/// The marks of the occurrences on the rows of read mode: the row, the chars of the name in the
/// text of the row, and whether it is written there.
pub fn read_marks(app: &App, pass: Pass) -> Vec<(usize, usize, usize, bool)> {
    let list = app.nav.view(text(app)).marks;
    let Some(note) = crate::core::app::info::note(app).filter(|_| !list.is_empty()) else {
        return Vec::new();
    };
    let src = crate::core::ui::doc_lines(app, pass, note);
    let shown = crate::core::app::fit::shown(app, pass);
    if src.is_empty() || shown.rows.len() != src.len() {
        return Vec::new();
    }
    let at = |line: usize, column: usize| {
        crate::core::app::cursor_map::source_to_shown_in(
            &shown.text,
            &shown.rows,
            (&shown.code, &shown.note),
            &src[..],
            (line, column),
        )
    };
    let marks = list.iter().filter_map(|o| {
        let ((row, from), (end, to)) = (at(o.line, o.from), at(o.line, o.to - 1));
        (row == end).then_some((row, from, to + 1, o.writes))
    });
    marks.collect()
}

/// The marks of the occurrences on the rows of write mode, from its spans: the row, the cells of
/// the name, and whether it is written there.
pub fn write_marks(
    app: &App,
    spans: &[crate::core::app::write_rows::RowSpan],
) -> Vec<(usize, usize, usize, bool)> {
    let list = app.nav.view(text(app)).marks;
    let marks = list.iter().filter_map(|o| {
        let span = &spans[crate::core::app::write_rows::cursor_span(spans, (o.line, o.from))?];
        let inside = span.chars.iter().any(|(p, _)| *p == (o.line, o.to - 1));
        inside.then(|| {
            (
                span.row,
                span.x_of((o.line, o.from)),
                span.x_of((o.line, o.to)),
                o.writes,
            )
        })
    });
    marks.collect()
}
