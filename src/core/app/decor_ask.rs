//! The asks for the highlight of the code that the screen shows (DOC-3, ASYNC-4, TICKET-9): before
//! each frame after messages, the core asks the runtime for the highlight of the windows of the
//! documents that show. The runtime puts it into the cache of the view, away from the loop, and
//! the view draws plain code until it is there (DOC-6). An ask of what the cache has costs the
//! runtime no work.
use super::*;
use crate::core::editor::Pass;
use crate::text::decor::asks;

/// The asks for the code of the windows of the documents that show: the note pane, the float, and
/// the preview of the find panel. With `from`, the runtime needs the lines of the run whose first
/// chunks have that hash from that chunk on.
pub(crate) fn ask(app: &App, cmds: &mut Commands, from: Option<(u64, usize)>) {
    let h = usize::from(app.screen.height).max(1);
    // The rows of the model around a row: the screen, with a screen above and below it.
    let near = |row: usize| row.saturating_sub(2 * h)..row + 2 * h;
    let passes: &[Pass] = if app.docs.writer().float().is_some() { &[Pass::Screen, Pass::Front] } else { &[Pass::Front] };
    let mut out = Vec::new();
    for pass in passes {
        let seen = app.docs.writer().seen(*pass);
        let document = if seen.mode() == Mode::Write { seen.written_document() } else { seen.document() };
        if let Some(d) = document {
            out.extend(asks(d.kept(), near(seen.view().scroll()), from));
        }
    }
    if let Some((kept, line)) = app.docs.files().find().preview_rows() {
        out.extend(asks(kept, near(kept.row_of_line(line)), from));
    }
    // The asks of a frame name each run that a window wants, also none: a parse of a run that no
    // window wants stops (TICKET-10).
    let highlight = match from {
        None => crate::text::decor::Highlight::Frame(out),
        Some(_) if out.is_empty() => return,
        Some(_) => crate::text::decor::Highlight::Lines(out),
    };
    cmds.push(Cmd::Highlight(Box::new(highlight)));
}
