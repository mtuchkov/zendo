//! The layout: which side panels show, their widths, the top bar.
use super::{
    ALL_KEY, App, Cache, Facts, Focus, Frame, Line, Mode, Modifier, Paragraph, Rect, Span, Style,
    Theme, UnicodeWidthStr, draw_read, draw_write, pulse_bg, titled,
};
use crate::core::app::query;
use crate::core::app::{SESSIONS, attention, branch, info, mouse, version};
use crate::core::side::Side;
use crate::text::note_names;
use crate::text::worktree;

/// The width of a pane: the one you dragged, else a default.
fn pane_width(app: &App, p: Focus, total: u16) -> u16 {
    let key = mouse::pane_key(p).unwrap_or("note");
    if let Some(w) = query::state(app).widths.get(key) {
        return *w;
    }
    match p {
        Focus::Tree => (total / 4).clamp(28, 44),
        Focus::Claude => (total / 4).clamp(40, 60),
        Focus::Delta => (total / 3).clamp(56, 100),
        Focus::Note => NOTE_MIN,
    }
}

/// The least width of the note (PANES-11).
pub const NOTE_MIN: u16 = 50;

/// The least width of a side panel; the limits of the classes of the screen come from them
/// (SIDE-5).
fn side_min(side: Side) -> u16 {
    match side {
        Side::Tree => 28,
        Side::Chat | Side::Theme => 40,
        Side::Delta => 56,
    }
}

/// The width that the user gave a side panel, by a drag or by the keys (PANES-12).
fn user_width(app: &App, side: Side) -> Option<u16> {
    let key = match side {
        Side::Tree => "tree",
        Side::Chat => "chat",
        Side::Delta => "delta",
        Side::Theme => return None,
    };
    query::state(app).widths.get(key).copied()
}

/// The widths of the side panels `sides` in a screen `total` wide: the default ones give way
/// down to their least widths, so that the note keeps its least width; the ones that the user gave
/// stay (SIDE-8, SIDE-10).
pub fn side_widths(app: &App, sides: &[Side], total: u16) -> Vec<u16> {
    let mut widths: Vec<u16> = sides
        .iter()
        .map(|side| side_width(app, *side, total))
        .collect();
    let mut excess = (widths.iter().sum::<u16>() + NOTE_MIN).saturating_sub(total);
    for (side, w) in sides
        .iter()
        .zip(widths.iter_mut())
        .filter(|(side, _)| user_width(app, **side).is_none())
    {
        let give = excess.min(w.saturating_sub(side_min(*side)));
        (*w, excess) = (*w - give, excess - give);
    }
    // A side panel is never wider than the screen: the note then gives its place.
    let mut left = total;
    for w in widths.iter_mut().rev() {
        *w = (*w).min(left);
        left -= *w;
    }
    widths
}

/// The width of a side panel in a screen `total` wide.
fn side_width(app: &App, side: Side, total: u16) -> u16 {
    match side {
        Side::Tree => pane_width(app, Focus::Tree, total),
        Side::Chat => pane_width(app, Focus::Claude, total),
        Side::Delta => pane_width(app, Focus::Delta, total),
        Side::Theme => 40.min(total / 2),
    }
}

/// The side panels that show, left to right: the view of the side panels chooses them by the
/// class of the screen, the order of their opening and the widths that the user gave them
/// (SIDE-1 to SIDE-11). The layout tells it which panels are open and have something to show,
/// and their widths.
pub fn shown_sides(app: &App, width: u16) -> Vec<Side> {
    let shows = |side: Side| match side {
        Side::Tree => query::state(app).tree,
        Side::Chat => query::agent(app).view().shown(),
        Side::Delta => {
            query::docs(app).work_view().open
                && query::docs(app).library_view().current.is_some()
                && query::agent(app).view().pinned().is_none()
        }
        Side::Theme => query::picker(app).view().list.is_some(),
    };
    let all = [Side::Tree, Side::Chat, Side::Delta, Side::Theme];
    let open = all.map(|side| (side, shows(side)));
    let least = all.map(|side| (side, side_min(side)));
    let given = all.map(|side| (side, user_width(app, side)));
    let width = info::sized(app).then_some(width);
    info::side(app).view(width, NOTE_MIN, open, least, given)
}

/// The panes that show, left to right: the note and the side panels that are panes.
pub fn panes(app: &App, width: u16) -> Vec<Focus> {
    let sides = shown_sides(app, width);
    let pane = |side: &Side| match side {
        Side::Tree => Some(Focus::Tree),
        Side::Chat => Some(Focus::Claude),
        Side::Delta => Some(Focus::Delta),
        Side::Theme => None,
    };
    let left = sides.iter().filter(|side| side.left()).filter_map(pane);
    let right = sides.iter().filter(|side| !side.left()).filter_map(pane);
    left.chain([Focus::Note]).chain(right).collect()
}

pub(crate) fn draw_left(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, area: Rect) {
    let pass = fr.pass;
    if query::docs(app).writer().seen(pass).mode() == Mode::Write {
        draw_write(f, app, fr, t, area);
    } else {
        draw_read(f, app, fr, t, area);
    }
}

pub(crate) fn column(area: Rect, width: u16) -> Rect {
    let w = width.min(area.width.saturating_sub(4)).max(10);
    Rect {
        x: area.x + (area.width.saturating_sub(w)) / 2,
        width: w,
        ..area
    }
}

pub(crate) fn draw_top(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, area: Rect) {
    let left = top_path(app, fr);
    // PROFILE-8: the profile of the agents stands first, as the badge of the pane in the status bar.
    let badge = query::cfg(app)
        .agent_env
        .profile
        .as_ref()
        .map(|p| format!(" {p} "));
    let lead = badge.as_ref().map_or(0, |b| b.width() + 2);
    let badge = badge.map(|b| {
        [
            Span::styled(
                b,
                Style::new()
                    .bg(t.ext.doc)
                    .fg(t.bg)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("  "),
        ]
    });
    let spans = [Span::raw("  ")]
        .into_iter()
        .chain(badge.into_iter().flatten())
        .chain([Span::raw(left.clone())]);
    f.render_widget(
        Paragraph::new(Line::from(spans.collect::<Vec<_>>())).style(Style::new().fg(t.dim)),
        area,
    );
    let right = draw_top_right(f, app, fr, t, area);

    // CMD-11: a newer zendo shows as a message and the upgrade button, left of the other buttons.
    if query::update(app).view().latest.is_some() && query::picker(app).view().list.is_none() {
        let w = (UPGRADE_HINT.width() + 1 + UPGRADE.width()) as u16;
        let x = area.right().saturating_sub(right + 5 + w);
        if x > area.x + (lead + left.width()) as u16 + 4 {
            let line = Line::from(vec![
                Span::styled(format!("{UPGRADE_HINT} "), Style::new().fg(t.acc)),
                Span::styled(UPGRADE, switch(t, true)),
            ]);
            f.render_widget(
                Paragraph::new(line),
                Rect {
                    x,
                    width: w,
                    ..area
                },
            );
            let b = UPGRADE.width() as u16;
            fr.upgrade_button = Some(Rect {
                x: x + w - b,
                width: b,
                ..area
            });
        }
    }
}

/// The text at the left of the top bar: the branch of the context, then the path of the note in
/// write mode, of the notes or of the version that a held key shows.
fn top_path(app: &App, fr: &Cache) -> String {
    let pass = fr.pass;
    let left = match query::docs(app).writer().seen(pass).mode() {
        Mode::Write => match query::docs(app).writer().seen(pass).path() {
            Some(p) => info::rel(app, p),
            None => {
                let title =
                    note_names::title_of(&query::docs(app).writer().seen(pass).editor().text())
                        .unwrap_or_default();
                let p = version::new_note_path(app, if title.is_empty() { "note" } else { &title });
                format!("new note → {}", info::rel(app, &p))
            }
        },
        _ => match query::agent(app).view().pinned() {
            Some(ALL_KEY) => format!("{} · all notes", info::rel(app, &query::cfg(app).notes_dir)),
            // FILES-45, FILES-47: a held key names the version that it shows.
            _ if query::docs(app).library_view().peek.is_some() => {
                let doc = query::docs(app)
                    .library_view()
                    .current
                    .and_then(|p| version::doc_rel(app, p))
                    .unwrap_or_default();
                format!(
                    "{} · {doc}",
                    query::docs(app)
                        .library_view()
                        .peek
                        .map_or("", |o| o.name())
                )
            }
            // FILES-34: the path in the worktree; the head of the note names the worktree.
            _ => info::note_facts(app)
                .map(|n| worktree::in_worktree(&info::rel(app, n.path)))
                .unwrap_or_else(|| info::rel(app, &query::cfg(app).notes_dir)),
        },
    };
    // FILES-80: the branch of the context stands first, before the path.
    match branch::top_branch(app, pass) {
        Some(b) => format!("{b} · {left}"),
        None => left,
    }
}

/// The message of a newer zendo in the top line (CMD-11).
const UPGRADE_HINT: &str = "new version available";
/// The upgrade button in the top line (CMD-11).
pub const UPGRADE: &str = "[upgrade]";

/// The sound button in the top line (ATTN-7).
pub const SOUND: &str = "[sound]";
/// The music button in the top line (LOFI-10).
pub const MUSIC: &str = "[music]";

/// A button of the top line: blue while on, gray while off. Not struck through: Apple Terminal does
/// not show it (ATTN-7, LOFI-10).
fn switch(t: &Theme, on: bool) -> Style {
    Style::new().fg(if on { t.ext.doc } else { t.dim })
}

/// The right of the top line: the sessions that blink while their buttons are not on the screen
/// (ATTN-10), the music button (LOFI-10), and the sound button (ATTN-7). Returns its width.
fn draw_top_right(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, area: Rect) -> u16 {
    let chips: Vec<usize> = if fr.session_buttons.is_empty() {
        attention::blinks(app)
    } else {
        Vec::new()
    };
    let chip = |n: usize| {
        Style::new().fg(t.bg).bg(pulse_bg(
            app,
            t,
            n,
            if n >= SESSIONS {
                t.fg
            } else {
                super::cli::agent_bg(t, n)
            },
            fr.now(),
        ))
    };
    let mut pieces: Vec<(String, Style)> = chips
        .iter()
        .map(|n| (format!(" {} ", titled(app, *n)), chip(*n)))
        .collect();
    let shown = query::sound(app).view();
    pieces.push((MUSIC.into(), switch(t, shown.music)));
    pieces.push((SOUND.into(), switch(t, shown.sound)));
    let width = (pieces.iter().map(|(s, _)| s.width() + 2).sum::<usize>() - 2) as u16;
    let mut x = area.right().saturating_sub(width + 2);
    for (i, (text, style)) in pieces.into_iter().enumerate() {
        let r = Rect {
            x,
            width: (text.width() as u16).min(area.right().saturating_sub(x)),
            ..area
        };
        x += r.width + 2;
        f.render_widget(Paragraph::new(Span::styled(text, style)), r);
        match chips.get(i) {
            Some(n) => fr.session_buttons.push((r, *n)),
            None if i == chips.len() => fr.music_button = Some(r),
            None if i == chips.len() + 1 => fr.sound_button = Some(r),
            None => {}
        }
    }
    width
}

pub(crate) fn date_label(n: &Facts) -> String {
    let d = n.created.unwrap_or_else(|| n.modified.date_naive());
    let time = if n.created.is_none_or(|c| c == n.modified.date_naive()) {
        n.modified.format(" · %H:%M").to_string()
    } else {
        String::new()
    };
    format!("{}{}", d.format("%a %-d %b"), time)
}
