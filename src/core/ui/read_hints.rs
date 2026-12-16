//! The read pane without notes: the hints of the first steps (PANES-28, PANES-29).
use super::{App, Frame, Line, Modifier, Paragraph, Rect, Style, Theme};
use crate::core::app::info;
use crate::core::app::query;
use crate::keys;

/// The first hint without notes: the key of a new note, and where notes go (PANES-28).
fn no_notes_new(app: &App) -> String {
    let dir = info::rel(app, &query::cfg(app).notes_dir);
    app.keys
        .key(keys::Pane::Read, "new")
        .map_or(format!("A new note goes to {dir}."), |k| {
            format!("Press {k} to write the first one. It goes to {dir}.")
        })
}

/// The second hint without notes: the keys of the chat and of the help (PANES-28, PANES-29).
fn no_notes_keys(app: &App) -> String {
    use crate::keys::Pane;
    let chat = app
        .keys
        .key(Pane::Read, "chat")
        .map(|k| format!("{k} to talk to {}", info::names(app).agent));
    let help = app
        .keys
        .key(Pane::Global, "help")
        .map(|k| format!("{k} for keys"));
    let parts: Vec<String> = chat.into_iter().chain(help).collect();
    if parts.is_empty() {
        String::new()
    } else {
        format!("Press {}.", parts.join(", "))
    }
}

/// The read pane when there is no note, or while the first documents have not come (CORE-7).
pub(super) fn draw_no_notes(f: &mut Frame, app: &App, t: &Theme, col: Rect) {
    let y = col.y + col.height / 3;
    if info::waits_for_notes(app) {
        let msg = Line::styled("Reading the notes…", Style::new().fg(t.dim));
        return f.render_widget(
            Paragraph::new(msg),
            Rect {
                y,
                height: 1.min(col.height),
                ..col
            },
        );
    }
    let msg = vec![
        Line::styled(
            "No notes yet.",
            Style::new().fg(t.fg).add_modifier(Modifier::BOLD),
        ),
        Line::raw(""),
        Line::styled(no_notes_new(app), Style::new().fg(t.dim)),
        Line::styled(no_notes_keys(app), Style::new().fg(t.dim)),
    ];
    f.render_widget(
        Paragraph::new(msg),
        Rect {
            y,
            height: col.height.saturating_sub(y - col.y),
            ..col
        },
    );
}
