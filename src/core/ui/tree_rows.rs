//! The rows of the file tree: the indent, the icon or the letter of a change, the name, the place
//! of a move and its button, and the mark of a changed file.
use super::{
    Cache, Frame, Line, Modifier, Paragraph, Rect, Span, Style, Theme, UnicodeWidthStr, theme,
};
use crate::core::shared::tree::{Kind, Row};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// The change of a file of the worktree changed view: its letter, the place that its move leads
/// to, and the text of that move (FILES-83 to FILES-85).
pub(super) type Change = (char, Option<PathBuf>, String);

/// What the rows of the tree show beside the rows themselves: the scroll and the selection, the
/// open file, the deleted and the changed files, whether extensions show, the Notes view, and the
/// change of a file of the worktree changed view.
pub(super) struct RowsOf<'a> {
    pub(super) scroll: usize,
    pub(super) sel: usize,
    pub(super) current: Option<&'a Path>,
    /// The tree has the keys.
    pub(super) focused: bool,
    pub(super) deleted: &'a BTreeSet<PathBuf>,
    pub(super) marked: &'a BTreeSet<PathBuf>,
    pub(super) extensions: bool,
    pub(super) notes: bool,
    pub(super) change: &'a dyn Fn(&Path) -> Option<Change>,
}

/// The rows of the tree in `body`, from the scroll of `of`; each row takes a click, and a move
/// its button.
pub(super) fn draw_rows(
    f: &mut Frame,
    fr: &mut Cache,
    t: &Theme,
    rows: &[Row],
    (inner, body): (Rect, Rect),
    of: &RowsOf,
) {
    let (h, w) = (body.height as usize, inner.width as usize);
    for (i, row) in rows.iter().enumerate().skip(of.scroll).take(h) {
        let r = Rect {
            x: inner.x,
            y: body.y + (i - of.scroll) as u16,
            width: inner.width,
            height: 1,
        };
        fr.tree_rows.push((r, i));
        let is_current = of.current == Some(row.rel.as_path());
        let (mut line, way) = tree_line(t, row, (is_current, w), of);
        // FILES-84, FILES-85: the button of a move, at the end of its row.
        fr.tree_moves.extend(way.map(|(at, to)| {
            (
                Rect {
                    x: r.x + at,
                    width: 3,
                    ..r
                },
                to,
            )
        }));
        if i == of.sel && of.focused {
            line = line.style(Style::new().bg(t.sel));
        }
        f.render_widget(Paragraph::new(line), r);
    }
}

/// ` → a/long/place` in at most `room` columns: the end of the place stays, after ` → …`.
fn shorten_left(text: &str, room: usize) -> String {
    if text.width() <= room {
        return text.to_string();
    }
    let keep = room.saturating_sub(" → …".width());
    let tail: String = text
        .chars()
        .rev()
        .take(keep)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    if room < " → …".width() + 1 {
        String::new()
    } else {
        format!(" → …{tail}")
    }
}

/// One row: the indent, the icon (or the letter of a change), the name, and `Δ` for a file that
/// changed; and the column of the button of a move, with the place that it leads to.
fn tree_line(
    t: &Theme,
    row: &Row,
    (is_current, w): (bool, usize),
    of: &RowsOf,
) -> (Line<'static>, Option<(u16, PathBuf)>) {
    let change = (row.kind == Kind::File)
        .then(|| (of.change)(&row.rel))
        .flatten();
    let indent = "  ".repeat(row.depth);
    let (icon, name_style) = icon_of(t, row, is_current);
    let name = name_of(row, of.extensions);
    // FILES-35: a file that the worktree deleted is struck through.
    let name_style = if of.deleted.contains(&row.rel) {
        Style::new().fg(t.dim).add_modifier(Modifier::CROSSED_OUT)
    } else {
        name_style
    };
    let changed = row.kind == Kind::File && of.marked.contains(&row.rel);
    let mark = if changed { " Δ" } else { "" };
    let (icon, to, moved) = match change {
        // FILES-83, FILES-78: the letter of the change, and the dot of the open file after it.
        Some((letter, to, moved)) => (
            format!(" {letter}{} ", if is_current { "•" } else { " " }),
            to,
            moved,
        ),
        None => (icon.to_string(), None, String::new()),
    };
    let button = match (&to, of.deleted.contains(&row.rel)) {
        (None, _) => "",
        (Some(_), true) => " [→]",
        (Some(_), false) => " [←]",
    };
    // The new place of a move gives way from its left, so that the name keeps a few columns and
    // the button stays on the row (FILES-84).
    let avail = w.saturating_sub(indent.width() + 5 + mark.width() + button.width());
    let moved = shorten_left(&moved, avail.saturating_sub(name.width().min(8)));
    let room = avail.saturating_sub(moved.width());
    let name = if name.width() > room {
        name.chars()
            .take(room.saturating_sub(1))
            .collect::<String>()
            + "…"
    } else {
        name
    };
    let pad = w.saturating_sub(
        1 + indent.width() + 4 + name.width() + moved.width() + button.width() + mark.width(),
    );
    // The extension in the color of its kind of file.
    let notes = of.notes;
    let cut = if row.kind == Kind::File && !row.section && !notes {
        name.rfind('.').filter(|i| *i > 0)
    } else {
        None
    };
    let (stem, ext) = match cut {
        Some(i) => (name[..i].to_string(), name[i..].to_string()),
        None => (name, String::new()),
    };
    let line = Line::from(vec![
        Span::raw(" "),
        Span::raw(indent),
        Span::styled(
            icon,
            Style::new().fg(if is_current { t.acc } else { t.dim }),
        ),
        Span::styled(stem, name_style),
        Span::styled(ext, name_style.fg(theme::ext_color(&t.ext, &row.name))),
        Span::styled(moved, Style::new().fg(t.dim)),
        Span::raw(" ".repeat(pad)),
        Span::styled(button, Style::new().fg(t.acc)),
        Span::styled(mark, Style::new().fg(t.acc2)),
    ]);
    let at = u16::try_from(w.saturating_sub(mark.width() + 3)).unwrap_or(0);
    (line, to.map(|to| (at, to)))
}

/// The icon of a row and the style of its name.
fn icon_of(t: &Theme, row: &Row, is_current: bool) -> (&'static str, Style) {
    match row.kind {
        // A main material of the project: first class, in the plain text color and bold.
        Kind::Dir { open } if row.section => (
            if open { "[-] " } else { "[+] " },
            Style::new().fg(t.fg).add_modifier(Modifier::BOLD),
        ),
        // `§` and `•`: every font of `zendo setup fonts` has them, so they take one cell.
        Kind::File if row.section && !is_current => {
            (" §  ", Style::new().fg(t.fg).add_modifier(Modifier::BOLD))
        }
        Kind::Dir { open } => (if open { "[-] " } else { "[+] " }, Style::new().fg(t.dim)),
        Kind::File if is_current => (" •  ", Style::new().fg(t.fg).add_modifier(Modifier::BOLD)),
        Kind::File => ("    ", Style::new().fg(t.fg)),
        // FILES-69: a head of the Notes view.
        Kind::Head => ("", Style::new().fg(t.dim).add_modifier(Modifier::BOLD)),
    }
}

/// The name of a row: a folder ends with `/`, and markdown is the default, so its extension shows
/// only with `all`, in the text view, where files of every kind are.
fn name_of(row: &Row, all: bool) -> String {
    match row.kind {
        _ if row.section => row.name.clone(),
        Kind::Head => row.name.clone(),
        Kind::Dir { .. } => format!("{}/", row.name),
        Kind::File if all => row.name.clone(),
        Kind::File => row.name.trim_end_matches(".md").to_string(),
    }
}
