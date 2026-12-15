//! The head line and the footer of the file tree.
use super::{
    App, Cache, Frame, Line, Modifier, Paragraph, Rect, Span, Style, Theme, UnicodeWidthStr,
    markdown,
};
use crate::core::app::info;

/// The file name filter in the head, while it is on.
pub(super) struct FilterOf {
    /// The text of the filter, and the column of its cursor.
    pub(super) text: String,
    pub(super) cursor: usize,
    /// The text of the filter with its selection.
    pub(super) spans: Vec<Span<'static>>,
    /// The count of the rows, or the key that opens while the filter is empty.
    pub(super) count: String,
    /// `[.*]` is on, and the pattern is not valid.
    pub(super) regex: bool,
    pub(super) bad: bool,
    /// The tree has the keys.
    pub(super) focused: bool,
}

/// The names of the head without a filter.
pub(super) struct HeadNames {
    /// The project and its main materials, or the count of the files.
    pub(super) label: String,
    /// The name of the view, and the key of the next view.
    pub(super) name: String,
    pub(super) key: String,
    /// The worktree changed view shows: its name is a button after the first click (FILES-91).
    pub(super) changed: bool,
    pub(super) armed: bool,
}

/// The head line with the file name filter: a long filter shows its end; the cursor stays in the
/// field.
pub(super) fn draw_filter(f: &mut Frame, fr: &mut Cache, t: &Theme, head: Rect, filter: FilterOf) {
    let dim = Style::new().fg(t.dim);
    let w = head.width as usize;
    let (q, count) = (&filter.text, &filter.count);
    let room = (w.saturating_sub(9 + count.width())).max(1);
    let (text, x) = if q.width() > room {
        let tail: String = q
            .chars()
            .rev()
            .take(room)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        (
            vec![Span::styled(tail, Style::new().fg(t.fg))],
            filter.cursor.saturating_sub(q.width() - room),
        )
    } else {
        (filter.spans, filter.cursor)
    };
    let line = Line::from(
        [Span::styled("` ", Style::new().fg(t.acc))]
            .into_iter()
            .chain(text)
            .collect::<Vec<_>>(),
    );
    f.render_widget(
        Paragraph::new(line),
        Rect {
            x: head.x + 1,
            width: head.width.saturating_sub(1),
            ..head
        },
    );
    let button = super::find::draw_regex_button(
        f,
        filter.regex,
        filter.bad,
        t,
        Rect {
            width: head.width + 2,
            ..head
        },
    );
    fr.find_regex = Some(button);
    let right = button.x.saturating_sub(1);
    f.render_widget(
        Paragraph::new(Line::styled(count.clone(), dim)),
        Rect {
            x: right.saturating_sub(count.width() as u16),
            width: count.width() as u16,
            ..head
        },
    );
    if filter.focused {
        f.set_cursor_position((head.x + 3 + x as u16, head.y));
    }
}

/// The head line without a filter: the project and the view.
pub(super) fn draw_head(f: &mut Frame, fr: &mut Cache, t: &Theme, head: Rect, names: HeadNames) {
    let dim = Style::new().fg(t.dim);
    let w = head.width as usize;
    let HeadNames {
        label,
        name,
        key,
        changed,
        armed,
    } = names;
    let filt = format!("{name}{key}");
    // The name of the project ends with `…` before it touches the name of the view.
    let room = w.saturating_sub(1 + filt.width() + 1);
    let label = if label.width() > room {
        label
            .chars()
            .take(room.saturating_sub(1))
            .collect::<String>()
            + "…"
    } else {
        label
    };
    f.render_widget(
        Paragraph::new(Line::styled(label, dim.add_modifier(Modifier::BOLD))),
        Rect {
            x: head.x + 1,
            width: head.width.saturating_sub(1),
            ..head
        },
    );
    let at = Rect {
        x: head.right().saturating_sub(filt.width() as u16),
        width: (name.width() as u16).min(head.width),
        ..head
    };
    // FILES-91: the name of the worktree changed view takes two clicks; after the first it is a button.
    let style = if armed {
        Style::new().fg(t.bg).bg(t.acc2)
    } else {
        dim
    };
    f.render_widget(Paragraph::new(Line::styled(name, style)), at);
    f.render_widget(
        Paragraph::new(Line::styled(key.clone(), dim)),
        Rect {
            x: at.right(),
            width: key.width() as u16,
            ..head
        }
        .intersection(head),
    );
    fr.tree_base = changed.then_some(at);
}

/// The footer: what the selected item is, `about`, and the start of its rules for the agent.
pub(super) fn tree_foot(
    app: &App,
    (about, rules): (Option<&str>, &[&str]),
    t: &Theme,
    w: usize,
) -> Vec<Line<'static>> {
    let dim = Style::new().fg(t.dim);
    let mut foot: Vec<Line> = Vec::new();
    let fw = w.saturating_sub(2);
    if let Some(about) = about {
        foot.extend(
            markdown::wrap(
                vec![Span::styled(
                    about.trim().to_string(),
                    Style::new().fg(t.fg),
                )],
                fw,
                " ",
                " ",
            )
            .into_iter()
            .take(4),
        );
    }
    if let Some(last) = rules.last() {
        let first = last.trim().split(['\n', '.']).next().unwrap_or("").trim();
        let text = format!(
            "for {}: {first}{}",
            info::names(app).agent,
            if rules.len() > 1 {
                format!(" (+{} more)", rules.len() - 1)
            } else {
                String::new()
            }
        );
        foot.extend(
            markdown::wrap(
                vec![Span::styled(text, dim.add_modifier(Modifier::ITALIC))],
                fw,
                " ",
                " ",
            )
            .into_iter()
            .take(2),
        );
    }
    foot
}

/// The footer of a worktree view: the recap of the whole diff of the worktree (FILES-28), its time
/// and text, and whether a new one is being written.
pub(super) fn worktree_foot(
    recap: Option<(String, &str)>,
    writing: bool,
    t: &Theme,
    w: usize,
) -> Vec<Line<'static>> {
    let dim = Style::new().fg(t.dim);
    let head = match &recap {
        Some((at, _)) => format!(
            "RECAP · {at}{}",
            if writing { " · writing a new one" } else { "" }
        ),
        None if writing => "RECAP · writing it".to_string(),
        None => "RECAP · comes when the worktree has changes".to_string(),
    };
    let mut foot = vec![Line::styled(
        format!(" {head}"),
        dim.add_modifier(Modifier::BOLD),
    )];
    let text = recap.map(|(_, text)| text).unwrap_or_default();
    let body = text.lines().flat_map(|l| {
        markdown::wrap(
            vec![Span::styled(l.trim().to_string(), Style::new().fg(t.fg))],
            w.saturating_sub(2),
            " ",
            "   ",
        )
    });
    foot.extend(body.take(10));
    foot
}
