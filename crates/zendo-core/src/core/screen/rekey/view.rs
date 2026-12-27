//! The view of the change of a key (VIEW-1): the key float over the screen, with the action, its
//! keys, the choices, the clash and the suggestions (REKEY-2, REKEY-3, REKEY-11, REKEY-15,
//! REKEY-25, REKEY-26, REKEY-29), and the key that a click made a button (REKEY-1).
use super::{Choice, FloatButton, KeyFloat, KeyTarget, Rekey, hints};
use crate::core::shared::profile::Names;
use crate::keys;
use crate::keys::KEYS_APART;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph};
use std::time::{Duration, Instant};
use unicode_width::UnicodeWidthStr;

/// The time without a key after which the float says that the OS or the terminal can take it
/// (REKEY-15).
const NO_KEY: Duration = Duration::from_secs(5);

/// The colors of the float, from the theme of the parent.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub fg: Color,
    pub bg: Color,
    pub dim: Color,
    pub acc: Color,
    pub acc2: Color,
    pub del: Color,
    pub panel: Color,
}

/// What the screen shows of the change of a key: the key that a click made a button, which the
/// status bar and the help show as one (REKEY-1), the rows of the open float, 0 while it is
/// closed, and the key of the open float, whose keys the float draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shown {
    pub button: Option<KeyTarget>,
    pub rows: u16,
    pub float: Option<KeyTarget>,
}

/// A row of the key float with buttons: its index, and the column, the width and the button of
/// each.
type ButtonRow = (usize, Vec<(u16, u16, FloatButton)>);

/// The rows of the float before its suggestions: the action, its keys, the note of the first key,
/// the choices, the ask and the message, with their empty rows.
const ROWS: u16 = 8;

/// The rows of the suggestions: an empty row and the row of the keys.
const SUGGESTION_ROWS: u16 = 2;

impl<A> Rekey<A> {
    /// What the screen shows (VIEW-1).
    pub fn view(&self) -> Shown {
        let rows = |f: &KeyFloat| {
            if f.suggestions.is_empty() {
                ROWS
            } else {
                ROWS + SUGGESTION_ROWS
            }
        };
        Shown {
            button: self.button.as_ref().map(|(t, _)| *t),
            rows: self.float.as_ref().map_or(0, rows),
            float: self.float.as_ref().map(|f| f.target),
        }
    }

    /// Draw the open float in the area `r` of its layer at `now`, over everything, with `keys`, the
    /// keys of its action in the keymap, and the names of the agent in the help of the action. It
    /// gives the places of its buttons; only the rows inside the float take a click.
    pub fn draw(
        &self,
        f: &mut Frame,
        r: Rect,
        look: &Look,
        keys: &[keys::KeySeq],
        names: &Names,
        now: Instant,
    ) -> Vec<(Rect, FloatButton)> {
        let Some(kf) = self.float.as_ref() else {
            return Vec::new();
        };
        let late = now.saturating_duration_since(kf.opened) > NO_KEY;
        let help = names.fill(hints::help(kf.target.pane, kf.target.action));
        let (lines, rows) = lines(kf, look, keys, &help, late);
        let inside = rows.into_iter().filter(|(i, _)| (*i as u16) + 2 < r.height);
        let place = |i: usize, (x, width, b): (u16, u16, FloatButton)| {
            let at = Rect {
                x: r.x + 1 + x,
                y: r.y + 1 + i as u16,
                width,
                height: 1,
            };
            (at, b)
        };
        let buttons = inside
            .flat_map(|(i, list)| list.into_iter().map(move |b| place(i, b)))
            .collect();
        f.render_widget(Clear, r);
        let block = Block::bordered()
            .title(" change a key ")
            .border_style(Style::new().fg(look.acc2))
            .style(Style::new().bg(look.panel));
        f.render_widget(Paragraph::new(lines).block(block), r);
        buttons
    }
}

/// The lines of the key float, with `of_action`, the keys of its action in the keymap, and the
/// buttons of each row that has some. The row of a message is there from the start, so that the
/// float does not grow when the hint comes (`late`).
pub(super) fn lines(
    kf: &KeyFloat,
    t: &Look,
    of_action: &[keys::KeySeq],
    help: &str,
    late: bool,
) -> (Vec<Line<'static>>, Vec<ButtonRow>) {
    let tg = kf.target;
    let dim = Style::new().fg(t.dim);
    let mut keys = vec![Span::raw("  keys: ")];
    for (i, &k) in of_action.iter().enumerate() {
        let style = if k == tg.key {
            Style::new().fg(t.bg).bg(t.acc2)
        } else {
            Style::new().fg(t.fg)
        };
        let apart = Span::styled(if i > 0 { KEYS_APART } else { "" }, dim);
        keys.extend([apart, Span::styled(k.label(), style)]);
    }
    let ask = match (kf.first, kf.choice) {
        (Some(first), _) => format!(
            "{} … press the second key of the sequence; esc drops it",
            first.label()
        ),
        (None, Choice::Replace) => format!("press the new key for {}", tg.key.label()),
        (None, Choice::Add) => "press the key to add".to_string(),
    };
    let (choice_line, choice_buttons) = buttons(t, "  ", choices(kf.choice));
    let title = Style::new().fg(t.acc).add_modifier(Modifier::BOLD);
    let mut lines = vec![
        Line::from(vec![
            Span::styled(format!("  {}", tg.action), title),
            Span::styled(format!(" · {} · {help}", tg.pane.name()), dim),
        ]),
        Line::from(keys),
        Line::styled("  the hints and the help show the first key", dim),
        Line::raw(""),
        choice_line,
        Line::raw(""),
        Line::styled(format!("  {ask} · esc closes"), Style::new().fg(t.fg)),
    ];
    let mut rows = vec![(4, choice_buttons)];
    lines.push(match kf.message.as_deref() {
        Some(m) => Line::styled(format!("  {m}"), Style::new().fg(t.del)),
        None if late => Line::styled(
            "  no key came? the OS or the terminal can take a key first",
            dim,
        ),
        None => Line::raw(""),
    });
    if !kf.suggestions.is_empty() {
        let label = |k: &keys::KeySeq| {
            (
                format!("[{}]", k.label()),
                FloatButton::Suggestion(*k),
                false,
            )
        };
        let (mut l, b) = buttons(t, "  try: ", kf.suggestions.iter().map(label).collect());
        l.spans.push(Span::styled(
            if kf.from_model { "from the model" } else { "" },
            dim,
        ));
        lines.push(Line::raw(""));
        rows.push((lines.len(), b));
        lines.push(l);
    }
    (lines, rows)
}

fn choices(on: Choice) -> Vec<(String, FloatButton, bool)> {
    [("[replace]", Choice::Replace), ("[add]", Choice::Add)]
        .into_iter()
        .map(|(s, c)| (s.to_string(), FloatButton::Choice(c), c == on))
        .chain([("[remove]".to_string(), FloatButton::Remove, false)])
        .collect()
}

/// A line of buttons after `prefix`, and the column, the width and the button of each; an active
/// button stands out.
fn buttons(
    t: &Look,
    prefix: &str,
    list: Vec<(String, FloatButton, bool)>,
) -> (Line<'static>, Vec<(u16, u16, FloatButton)>) {
    let mut x = prefix.width() as u16;
    let mut spans = vec![Span::raw(prefix.to_string())];
    let mut at = Vec::new();
    for (label, b, on) in list {
        at.push((x, label.width() as u16, b));
        x += label.width() as u16 + 2;
        let style = if on {
            Style::new().fg(t.bg).bg(t.acc)
        } else {
            Style::new().fg(t.fg)
        };
        spans.push(Span::styled(label, style));
        spans.push(Span::raw("  "));
    }
    (Line::from(spans), at)
}
