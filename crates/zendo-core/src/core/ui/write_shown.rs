//! The head of write mode: the head of the note as in read mode, and the head of a file with no
//! facts of a note, as the float: the name of its file, and the date of the float. Each heading of
//! the text stays in the text (NOTE-52). The editor draws the rows of the text under it
//! (`Docs::draw_write`).
use super::super::{App, Line, Pass, Theme, float_date, name_rows, note_head};
use crate::core::app::info;
use crate::core::app::query;

/// The head of write mode of the pass at the width `w`.
pub(super) fn write_head(app: &App, pass: Pass, t: &Theme, w: usize) -> Vec<Line<'static>> {
    let docs = query::docs(app);
    let path = docs.path_in(pass).cloned().unwrap_or_default();
    // The float has its own head: the name of its file, and the time when it opened (FLOAT-7).
    let note = info::note_facts(app).filter(|n| !docs.float_in(pass) && n.path == path);
    let mut out = match note {
        Some(n) => note_head(app, &n, w, t),
        None => name_rows(&path, w, t),
    };
    out.extend(float_date(app, pass, t));
    out
}
