//! The asks for the highlight of the code that the screen shows (DOC-3, ASYNC-4, TICKET-9): before
//! each frame after messages, the core asks the runtime for the highlight of the windows of the
//! documents that show. The runtime puts it into the cache of the view, away from the loop, and
//! the view draws plain code until it is there (DOC-6). An ask of what the cache has costs the
//! runtime no work.
use super::{App, Cmd, Commands, Focus, Mode};
use crate::core::editor::Pass;
use crate::text::decor::asks;

/// The asks for the code of the windows of the documents that show: the note pane, the float, and
/// the preview of the find panel; and of the messages of the chat. Each ask carries the text of its run, which the model shares: the
/// runtime never needs more lines.
pub(crate) fn ask(app: &App, cmds: &mut Commands) {
    let h = usize::from(app.screen.height).max(1);
    // The rows of the model around a row: the screen, with a screen above and below it.
    let near = |row: usize| row.saturating_sub(2 * h)..row + 2 * h;
    let passes: &[Pass] = if app.docs.writer().float().is_some() {
        &[Pass::Screen, Pass::Front]
    } else {
        &[Pass::Front]
    };
    let mut out = Vec::new();
    for pass in passes {
        let seen = app.docs.writer().seen(*pass);
        let document = if seen.mode() == Mode::Write {
            seen.written_document()
        } else {
            seen.document()
        };
        if let Some(d) = document {
            out.extend(asks(d.kept(), near(seen.view().scroll())));
        }
    }
    if let Some((kept, line)) = app.docs.find_view().preview.and_then(|p| p.rows) {
        out.extend(asks(kept, near(kept.row_of_line(line))));
    }
    // The code of the messages of the chat: at the end of the thread that the session view that
    // waits draws, else around the window of the chat pane (DOC-3, ASYNC-4, HANDOFF-1).
    if crate::core::ui::layout(app, Pass::Front).base == crate::core::ui::Base::Hold {
        let tail = app.agent.view().tail(
            &crate::core::app::info::key(app),
            app.agent.threads(),
            app.now,
        );
        out.extend(tail.asks(tail.len().saturating_sub(2 * h)..tail.len()));
    } else if app.agent.view().shown() {
        let rows = app.agent.view().rows(app.agent.threads()).drawn();
        let on = app.agent.view().transcript().on() && app.focus == Focus::Claude;
        out.extend(rows.asks(near(app.agent.view().start_rows(&rows, h, on))));
    }
    // The asks of a frame name each run that a window wants, also none: a parse of a run that no
    // window wants stops (TICKET-10).
    cmds.push(Cmd::Highlight(Box::new(
        crate::text::decor::Highlight::Frame(out),
    )));
}
