//! The theme picker, the layers of the stack, the popup of a worktree and the questions.
use super::overlay_keys::{answers, draw_help, music_question};
use super::{
    App, Block, Cache, Clear, Frame, Line, Paragraph, Rect, ScreenLayout, Span, Style, THEMES,
    Theme, UnicodeWidthStr, draw_chip_view, draw_find, markdown,
};
use crate::core::app;
use crate::core::app::query;
use crate::core::app::{info, worktree};

pub(in crate::core) fn draw_themes(
    f: &mut Frame,
    app: &App,
    fr: &mut Cache,
    t: &Theme,
    area: Rect,
) {
    f.render_widget(Block::new().style(Style::new().bg(t.panel)), area);
    let inner = Rect {
        x: area.x + 2,
        y: area.y + 1,
        width: area.width.saturating_sub(4),
        height: area.height.saturating_sub(1),
    };
    let dim = Style::new().fg(t.dim);
    let mut lines = vec![Line::styled("THEME", dim), Line::raw("")];
    let row = query::look(app).view().list;
    for (i, th) in THEMES.iter().enumerate() {
        let sel = Some(i) == row;
        let mut spans = vec![
            Span::styled(if sel { "› " } else { "  " }, Style::new().fg(t.acc)),
            Span::styled(format!("{:<9}", th.name), Style::new().fg(t.fg)),
            Span::styled(format!("{:<14}", th.blurb), dim),
        ];
        for c in [th.bg, th.fg, th.acc, th.acc2, th.acc3] {
            spans.push(Span::styled("██", Style::new().fg(c)));
            spans.push(Span::raw(" "));
        }
        let mut l = Line::from(spans);
        if sel {
            l = l.style(Style::new().bg(t.sel));
        }
        lines.push(l);
        lines.push(Line::raw(""));
    }
    lines.push(Line::raw(""));
    for s in [
        "The note changes as you move.",
        "Your choice is saved in .zendo/.",
    ] {
        lines.push(Line::styled(s, dim));
    }
    font_tip(app, fr, t, inner, &mut lines);
    f.render_widget(Paragraph::new(lines), inner);
}

/// Under the themes: the tip while a font is missing or the terminal has no working recipe
/// (FONT-37), and the font list with a working recipe (FONT-34). Keeps the rects of the list.
fn font_tip(app: &App, fr: &mut Cache, t: &Theme, inner: Rect, lines: &mut Vec<Line<'static>>) {
    let shown = query::look(app).fonts();
    fr.font_items.clear();
    lines.push(Line::raw(""));
    if shown.tip {
        let text = "Fonts: run `zendo setup fonts`.";
        lines.extend(markdown::wrap(
            vec![Span::styled(text, Style::new().fg(t.dim))],
            inner.width as usize,
            "",
            "",
        ));
    }
    let Some(button) = shown.button else {
        fr.font_button = None;
        return;
    };
    let row = |lines: &Vec<Line>, w: usize| {
        let y = inner.y + lines.len() as u16;
        (y < inner.bottom()).then_some(Rect {
            x: inner.x,
            y,
            width: (w as u16).min(inner.width),
            height: 1,
        })
    };
    fr.font_button = row(lines, button.width());
    lines.push(Line::styled(button, Style::new().fg(t.acc)));
    for (i, name) in shown.items.into_iter().enumerate() {
        let selected = Some(i) == shown.selected;
        let text = format!("  {} {}", if selected { "›" } else { " " }, name);
        fr.font_items.extend(row(lines, text.width()));
        let style = if selected {
            Style::new().fg(t.fg).bg(t.sel)
        } else {
            Style::new().fg(t.dim)
        };
        lines.push(Line::styled(text, style));
    }
}

/// The lines of the popup before a file action in a worktree, `width` wide.
fn confirm_lines(app: &App, t: &Theme, width: u16) -> Vec<Line<'static>> {
    let text = worktree::confirm_text(app).unwrap_or_default();
    markdown::wrap(
        vec![Span::styled(text, Style::new().fg(t.fg))],
        width.saturating_sub(4) as usize,
        "  ",
        "  ",
    )
}

/// The area of the popup in the middle of `area`: 60 chars wide, as high as its text.
pub(super) fn confirm_rect(app: &App, t: &Theme, area: Rect) -> Rect {
    let w = 60.min(area.width);
    super::layers::centered(area, w, confirm_lines(app, t, w).len() as u16 + 2)
}

/// FILES-37: the popup before a file action in a worktree while the agent of the session answers,
/// in the area `r` of its layer.
fn draw_confirm(f: &mut Frame, app: &App, t: &Theme, r: Rect) {
    let lines = confirm_lines(app, t, r.width);
    f.render_widget(Clear, r);
    let block = Block::bordered()
        .title(" the agent works ")
        .border_style(Style::new().fg(t.acc2))
        .style(Style::new().bg(t.panel));
    f.render_widget(Paragraph::new(lines).block(block), r);
}

/// The layers of the stack from the bottom up, so the one opened last is on top (OVERLAY-2,
/// LAYOUT-5), each in its area of the layout. The find panel and the help under the float are
/// drawn with the screen behind the float; the help over the float, with the float. The help and
/// the find panel cover what is under them for the mouse (MOUSE-4).
pub(super) fn draw_overlays(
    f: &mut Frame,
    app: &App,
    fr: &mut Cache,
    lay: &ScreenLayout,
    pass: super::Pass,
) {
    use crate::core::app::overlays::Overlay;
    let theme = *info::theme(app);
    let on_float = |yes: bool| if yes { theme.on_float() } else { theme };
    for &super::Layer { overlay, area: r } in &lay.layers {
        let over_float = query::overlays(app).over(Overlay::Help, Overlay::Float);
        match overlay {
            Overlay::Find if pass == super::Pass::Screen => {
                fr.cover();
                draw_find(f, app, fr, &theme, r);
            }
            Overlay::Help if over_float == (pass == super::Pass::Front) => {
                fr.cover();
                // The help over the float is in the float too, for the mouse.
                fr.float = lay.float.filter(|_| over_float);
                draw_help(f, app, fr, &on_float(over_float), r);
            }
            Overlay::Find | Overlay::Help => continue,
            // `draw_float` draws the float, with the screen behind it dim, before the layers over it.
            Overlay::Float if pass == super::Pass::Front => {}
            Overlay::Float => continue,
            // The chip window and the popup of a worktree belong to the screen behind a float.
            Overlay::ChipView | Overlay::WorktreeConfirm | Overlay::BasePick
                if pass == super::Pass::Front =>
            {
                continue;
            }
            _ => draw_layer(f, app, fr, (overlay, r), pass),
        }
        fr.layers.push((overlay, r));
    }
}

/// The layer `overlay` in its area `r`, in a pass where it shows; `draw_overlays` draws the find
/// panel, the help and the float itself.
fn draw_layer(
    f: &mut Frame,
    app: &App,
    fr: &mut Cache,
    (overlay, r): (app::overlays::Overlay, Rect),
    pass: super::Pass,
) {
    use crate::core::app::overlays::Overlay;
    let theme = *info::theme(app);
    match overlay {
        // `draw_overlays` draws these layers itself and gives none of them here.
        Overlay::Find | Overlay::Help | Overlay::Float => {}
        Overlay::BasePick => super::base_pick::draw_base_pick(f, app, fr, &theme, r),
        Overlay::ChipView => draw_chip_view(f, app, fr, &theme, r),
        Overlay::WorktreeConfirm => draw_confirm(f, app, &theme, r),
        // The status bar draws the question of a file action in its line.
        Overlay::FilePrompt => {}
        Overlay::Conflict => {
            (fr.conflict_answers, fr.conflict_explain) =
                super::conflict::draw_conflict(f, app, &theme, r)
        }
        Overlay::MusicQuestion => {
            fr.music_answers = question(
                f,
                &theme,
                r,
                " lofi music ",
                &music_question(app),
                answers(app, "keep on", "turn off"),
            )
        }
        Overlay::WatchLimit => {
            fr.watch_limit_answers = super::watch_limit::draw_watch_limit(f, app, &theme, r)
        }
        Overlay::Tips => super::tips::draw_tips(f, app, fr, &theme, r),
        Overlay::CodexTrust => fr.codex_answers = super::codex_trust::draw(f, app, &theme, r),
        Overlay::RecipeQuestion => {
            fr.recipe_answers = question(
                f,
                &theme,
                r,
                " font ",
                &super::layers::recipe_question(app),
                answers(app, "yes", "no"),
            )
        }
        Overlay::KeepSettings => super::keep_settings::draw_keep_settings(f, app, &theme, r),
        Overlay::SyntaxQuestion => {
            fr.syntax_answers = question(
                f,
                &theme,
                r,
                " syntax colors ",
                &super::layers::syntax_question(app),
                answers(app, "yes", "no"),
            )
        }
        Overlay::KeyFloat => super::rekey::draw_key_float(f, app, fr, &theme, r),
        // The question about the text of the float has the colors of the float.
        Overlay::ExternalQuestion => {
            let t = if query::docs(app).float_in(pass) {
                theme.on_float()
            } else {
                theme
            };
            fr.external_answers = question(
                f,
                &t,
                r,
                " external change ",
                &app::external_question(app),
                answers(app, "undo it", "keep it"),
            );
        }
    }
}

/// The lines of a question with two answers, `width` wide.
fn question_lines(
    t: &Theme,
    width: u16,
    text: &str,
    (yes, no): (&str, &str),
) -> Vec<Line<'static>> {
    let mut lines = markdown::wrap(
        vec![Span::styled(text.to_string(), Style::new().fg(t.fg))],
        width.saturating_sub(4) as usize,
        "  ",
        "  ",
    );
    lines.push(Line::raw(""));
    lines.push(Line::from(vec![
        Span::raw("  "),
        Span::styled(yes.to_string(), Style::new().fg(t.ext.doc)),
        Span::raw("   "),
        Span::styled(no.to_string(), Style::new().fg(t.dim)),
    ]));
    lines
}

/// The area of a question in the middle of `area`: 58 chars wide, as high as its text.
pub(super) fn question_rect(t: &Theme, area: Rect, text: &str) -> Rect {
    let w = 58.min(area.width);
    let rows = question_lines(t, w, text, ("", "")).len() as u16;
    super::layers::centered(area, w, rows + 2)
}

/// A question with two answers in the area `r` of its layer; the rects of the answers, when the
/// whole float fits.
fn question(
    f: &mut Frame,
    t: &Theme,
    r: Rect,
    title: &str,
    text: &str,
    (yes, no): (String, String),
) -> Option<(Rect, Rect)> {
    let (yes, no) = (yes.as_str(), no.as_str());
    let lines = question_lines(t, r.width, text, (yes, no));
    let (w, h, rows) = (r.width, r.height, lines.len() as u16);
    f.render_widget(Clear, r);
    let block = Block::bordered()
        .title(title.to_string())
        .border_style(Style::new().fg(t.ext.doc))
        .style(Style::new().bg(t.panel));
    f.render_widget(Paragraph::new(lines).block(block), r);
    // On a screen too small for the whole float, the answers take keys only: no rect points at a
    // line that is not drawn.
    let fits = h == rows + 2 && w as usize >= yes.width() + no.width() + 7;
    let (y, x) = (r.bottom().saturating_sub(2), r.x + 3);
    let button = |x: u16, s: &str| Rect {
        x,
        y,
        width: s.width() as u16,
        height: 1,
    };
    fits.then(|| (button(x, yes), button(x + yes.width() as u16 + 3, no)))
}
