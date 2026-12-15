//! The status bar.
use super::status_keys::{KeysOf, NoteKeys, bar_keys, question_key};
use super::{
    App, Cache, Focus, Frame, Line, Mode, Modifier, Paragraph, Rect, Span, Style, THEMES, Theme,
    UnicodeWidthStr, selection,
};
use crate::core::app;
use crate::core::app::wake::SHIMMER_AFTER;
use crate::core::app::{files_apply, info, overlays, selection as app_selection, write_large};
use crate::docs::structure;
use std::path::Path;
use std::time::Duration;

/// The chat pane has the keys.
fn claude(app: &App) -> bool {
    app.agent.view().shown()
        && app.focus == Focus::Claude
        && app.picker.view().list.is_none()
        && !app.overlays.has(overlays::Overlay::Find)
}

/// The status bar, one line: the question of a file takes its place while it is open (PANES-49).
pub(crate) fn draw_bottom(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, area: Rect) {
    if app.docs.library_view().prompt.is_some() {
        draw_file_prompt(f, app, t, area);
    } else {
        draw_status(f, app, fr, t, area);
    }
}

/// The status bar: the key of the help, the key hints, a tip with room, and the right side whole,
/// a message or else the state (PANES-26, PANES-27, TIPS-6).
fn draw_status(f: &mut Frame, app: &App, fr: &mut Cache, t: &Theme, area: Rect) {
    let (badge, color, keys) = bar_keys(app, fr, t, &keys_of(app, fr));
    let mut spans = vec![
        Span::raw("  "),
        Span::styled(
            format!(" {badge} "),
            Style::new().bg(color).fg(t.bg).add_modifier(Modifier::BOLD),
        ),
        Span::raw("  "),
    ];
    // The message of the status line (VIEW-1).
    let message = app.status.view().said;
    // The name of a document that loads for a while shimmers, before a message or a failure
    // (DOC-13, ZENDO-2).
    let loading = loading(app, fr.now());
    let after = message
        .clone()
        .or_else(|| info::agent_late(app).then(|| status_right(app, fr, claude(app))));
    let right = match &loading {
        Some((name, _)) => after
            .as_ref()
            .map_or_else(|| name.clone(), |m| format!("{name} · {m}")),
        None => message
            .clone()
            .unwrap_or_else(|| status_right(app, fr, claude(app))),
    };
    // The right side shows whole: the hints at the end give way, the help key stays.
    let room = (area.width as usize)
        .saturating_sub(right.width() + 2 + spans.iter().map(|s| s.content.width()).sum::<usize>());
    let fit = keys.iter().scan(0, |w, (k, v, _)| {
        *w += k.width() + v.width() + 4;
        Some(*w)
    });
    let n = fit.take_while(|w| *w <= room).count().max(1);
    let mut x = area.x + spans.iter().map(|s| s.content.width()).sum::<usize>() as u16;
    for (k, v, acts) in keys.into_iter().take(n) {
        // Each key of the hint is a target of a click; the key that a click made a button shows
        // as one (REKEY-1).
        for (rect, target) in super::rekey::hint_targets(app, &k, &acts, x, area.y) {
            fr.key_targets.push((rect, target));
        }
        let button = app.rekey.view().button.is_some_and(|b| {
            fr.key_targets
                .iter()
                .any(|(r, t)| *t == b && r.x >= x && r.x < x + k.width() as u16)
        });
        let style = if button {
            Style::new().fg(t.bg).bg(t.acc2)
        } else {
            Style::new().fg(t.fg)
        };
        x += (k.width() + v.width() + 4) as u16;
        spans.push(Span::styled(k, style));
        spans.push(Span::styled(format!(" {v}   "), Style::new().fg(t.dim)));
    }
    let used: usize = spans.iter().map(|s| s.content.width()).sum();
    let mut pad = (area.width as usize).saturating_sub(used + right.width() + 2);
    // A tip after the hints, when no message shows and it has room: it gives way first (TIPS-6).
    let tip = app.tips.status();
    if message.is_none() && pad >= tip.width() + 3 {
        spans.push(Span::styled(
            tip,
            Style::new().fg(t.dim).add_modifier(Modifier::ITALIC),
        ));
        pad -= tip.width();
    }
    spans.push(Span::raw(" ".repeat(pad)));
    // An error that turned a feature off shows in red (PROFILE-19).
    let red = message.as_ref().is_some_and(|m| app.red.contains(m));
    let style = Style::new().fg(if red { t.del } else { t.dim });
    match loading {
        Some((name, long)) => {
            spans.extend(shimmer(&name, long, t));
            spans.extend(after.map(|m| Span::styled(format!(" · {m}"), style)));
        }
        None => spans.push(Span::styled(right, style)),
    }
    f.render_widget(Paragraph::new(Line::from(spans)), area);
}

/// The name of the document that loads for `SHIMMER_AFTER` or longer at `now`, and how long.
fn loading(app: &App, now: app::At) -> Option<(String, Duration)> {
    let (path, since) = app.docs.library_view().loading?;
    let long = now.instant.saturating_duration_since(since);
    (long >= SHIMMER_AFTER).then(|| (info::rel(app, path), long))
}

/// The name in a light that runs over it: the text stays, its colors move with the time (DOC-13).
fn shimmer(name: &str, long: Duration, t: &Theme) -> Vec<Span<'static>> {
    let n = name.chars().count() as f32;
    let center = (long.as_millis() as f32 / 60.0) % (n + 8.0) - 4.0;
    let light = |i: usize| (1.0 - (i as f32 - center).abs() / 3.0).max(0.0);
    name.chars()
        .enumerate()
        .map(|(i, c)| {
            Span::styled(
                c.to_string(),
                Style::new().fg(super::theme::mix(t.dim, t.fg, light(i))),
            )
        })
        .collect()
}

/// What picks the keys of the status bar in the model, for the pass of the frame (PANES-29).
fn keys_of(app: &App, fr: &Cache) -> KeysOf {
    let pass = fr.pass;
    let claude = claude(app);
    let none_open = app.picker.view().list.is_none();
    let writer = app.docs.writer().seen(pass);
    let note = match writer.mode() {
        Mode::Read if writer.view().anchor().is_some() => NoteKeys::Select,
        Mode::Read if write_large::writes(app) => NoteKeys::WriteLarge,
        Mode::Read => NoteKeys::Read,
        Mode::Write => NoteKeys::Write {
            selected: writer.editor().selection().is_some(),
        },
    };
    let view = app.agent.view();
    let block = || {
        view.transcript()
            .block(&view.rows(app.agent.threads()).drawn())
            .is_some()
    };
    KeysOf {
        // A drag selects: the label shows while the selection holds text. A press that did not
        // move, and a press with ctrl that moved one char, is a click (PANES-45, LINK-1, LINK-9).
        drag: selection(app, pass).is_some_and(|s| !s.done)
            && app
                .pointer
                .view(app_selection::pointer_context(app))
                .selects,
        delta: app.docs.work_view().open && app.focus == Focus::Delta && none_open,
        tree: app.state.tree && app.focus == Focus::Tree && none_open,
        claude,
        transcript: (claude && view.transcript().on()).then(block),
        themes: !none_open,
        note,
    }
}

/// The right side without a message: a late agent, the sync, a missing project structure, the
/// agent, the found files, the words of the writer, the theme, or the words of the note.
fn status_right(app: &App, fr: &Cache, claude: bool) -> String {
    let (pass, themes) = (fr.pass, app.picker.view());
    // ZENDO-2: the screen is open with no wait for the agent; its failure shows here.
    if info::agent_late(app) {
        return format!("{} does not answer · zendo doctor", info::agent_label(app));
    }
    if let Some(s) = info::sync_label(app) {
        return s;
    }
    if info::structure_missing(app) && !claude {
        return format!("no {} · run zendo init", structure::FILE);
    }
    if claude {
        return if app.agent.link_view().ready {
            info::agent_short(app)
        } else {
            String::new()
        };
    }
    if app.overlays.has(overlays::Overlay::Find) {
        return format!("{} files", app.docs.find_view().rows.len());
    }
    match app.docs.writer().seen(pass).mode() {
        Mode::Write => {
            // The words of prose, as the word limit counts them.
            let words = fr.word_count;
            let saved = match (
                app.docs.writer().seen(pass).editor().dirty,
                app.docs.writer().seen(pass).saved_at(),
                app.docs.writer().seen(pass).path(),
            ) {
                (true, _, _) => "editing".to_string(),
                (false, Some(at), _) => format!("saved {}", at.format("%H:%M")),
                (false, None, Some(_)) => "saved".into(),
                (false, None, None) => "not saved yet".into(),
            };
            format!("{words} words · {saved}")
        }

        _ if themes.list.is_some() => THEMES[themes.theme].name.to_string(),
        _ if info::note(app).is_some() && fr.word_limit > 0 => {
            format!("{} / {} words", fr.word_count, fr.word_limit)
        }
        _ => info::note(app)
            .map(|_| format!("{} words", fr.word_count))
            .unwrap_or_default(),
    }
}

/// The line of the status bar while a question about a file is open: `delete a.md? y / n`, or a
/// field for a name or a folder, with the folder that `tab` completes to.
fn draw_file_prompt(f: &mut Frame, app: &App, t: &Theme, area: Rect) {
    use crate::core::library::prompt::FilePrompt;
    let Some(p) = &app.docs.library_view().prompt else {
        return;
    };
    let name = |rel: &Path| {
        rel.file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    let (badge, ask) = match p {
        FilePrompt::Delete(rel) => ("DELETE", format!("delete {}? ", name(rel))),
        FilePrompt::Rename(rel, _) => ("RENAME", format!("{} → ", name(rel))),
        FilePrompt::Move(rel, _) => ("MOVE", format!("{} to folder ", name(rel))),
        FilePrompt::NewFile(_) => ("NEW FILE", String::new()),
        FilePrompt::NewFolder(_) => ("NEW FOLDER", String::new()),
    };
    let mut spans = vec![
        Span::raw("  "),
        Span::styled(
            format!(" {badge} "),
            Style::new()
                .bg(t.acc2)
                .fg(t.bg)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw("  "),
        Span::styled(ask.clone(), Style::new().fg(t.fg)),
    ];
    let used = 2 + badge.width() + 2 + 2 + ask.width();
    let Some(text) = p.field() else {
        let yes = question_key(app, "yes");
        spans.push(Span::styled(format!("{yes} / n"), Style::new().fg(t.dim)));
        return f.render_widget(Paragraph::new(Line::from(spans)), area);
    };
    let ghost = files_apply::complete_folder(app, text.text())
        .and_then(|c| c.strip_prefix(text.text()).map(str::to_string))
        .unwrap_or_default();
    spans.extend(super::field::spans(
        text,
        Style::new().fg(t.fg).bg(t.panel),
        Style::new().fg(t.fg).bg(t.sel),
    ));
    spans.push(Span::styled(
        format!("{ghost} "),
        Style::new().fg(t.dim).bg(t.panel),
    ));
    let key = |a| question_key(app, a);
    let tab = if ghost.is_empty() {
        String::new()
    } else {
        format!("   {} complete", key("complete"))
    };
    // The operation waits: the line has the way out, then why, in place of the keys; a narrow
    // screen cuts the words first (B4B-261, B4B-280).
    match files_apply::prompt_waits(app) {
        Some(why) => spans.extend([
            Span::styled("   esc cancel", Style::new().fg(t.dim)),
            Span::styled(format!("   {why}"), Style::new().fg(t.fg)),
        ]),
        None => spans.push(Span::styled(
            format!("{tab}   {} ok   esc cancel", key("ok")),
            Style::new().fg(t.dim),
        )),
    }
    f.set_cursor_position((area.x + (used + text.cursor_width()) as u16, area.y));
    f.render_widget(Paragraph::new(Line::from(spans)), area);
}

/// One label for a group of keys: `h j k l` → `h/j/k/l`, `^⇧h ^⇧j` → `^⇧h/j`.
pub fn group_label(labels: &[&str]) -> String {
    let first: Vec<char> = labels
        .first()
        .map(|l| l.chars().collect())
        .unwrap_or_default();
    let prefix = first.len().saturating_sub(1);
    let same = labels.iter().all(|l| {
        l.chars().count() == first.len()
            && l.chars().take(prefix).eq(first[..prefix].iter().copied())
    });
    if !same {
        return labels.join("/");
    }
    let tails: Vec<String> = labels
        .iter()
        .map(|l| l.chars().skip(prefix).collect())
        .collect();
    format!(
        "{}{}",
        first[..prefix].iter().collect::<String>(),
        tails.join("/")
    )
}
