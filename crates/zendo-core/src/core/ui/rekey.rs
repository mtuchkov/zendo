//! The key float over the screen, and the keys that a click can change: in the status bar and in
//! the help (docs/zendo/panes/key-change.md, REKEY-1, REKEY-26).
use super::{App, Cache, Frame, Rect, Span, Style, Theme, UnicodeWidthStr};
use crate::core::app::info;
use crate::core::app::query;
use crate::core::screen::rekey::{KeyTarget, Look};
use crate::keys::KeyCode;
use crate::keys::{KEYS_APART, KeySeq, Pane};

/// A target for a key of an action, but not for `esc` (REKEY-28).
fn target(
    pane: Pane,
    action: &'static str,
    key: Option<KeySeq>,
    rect: Rect,
) -> Option<(Rect, KeyTarget)> {
    key.filter(|k| k.first.code != KeyCode::Esc)
        .map(|key| (rect, KeyTarget { pane, action, key }))
}

/// The targets of a hint of the status bar at column `x`: the first key of its action, or one key
/// for each part of a group label such as `h/j/k/l`.
pub(super) fn hint_targets(
    app: &App,
    label: &str,
    acts: &[(Pane, &'static str)],
    x: u16,
    y: u16,
) -> Vec<(Rect, KeyTarget)> {
    let parts: Vec<&str> = if acts.len() > 1 {
        label.split('/').collect()
    } else {
        vec![label]
    };
    if parts.len() != acts.len() {
        return Vec::new();
    }
    let mut cx = x;
    parts
        .iter()
        .zip(acts)
        .filter_map(|(part, (p, a))| {
            let rect = Rect {
                x: cx,
                y,
                width: part.width() as u16,
                height: 1,
            };
            cx += part.width() as u16 + 1;
            target(*p, a, query::key_seqs(app, *p, a).first().copied(), rect)
        })
        .collect()
}

/// The keys of an action in a row of the help, from column `x`, as `alt-b · ^⇧b`: a space stands
/// only inside a sequence, as `g g · home` (NAV-19); the key that a click made a button shows as
/// one.
pub(super) fn help_keys(
    app: &App,
    t: &Theme,
    pane: Pane,
    action: &'static str,
    x: u16,
    y: u16,
    targets: &mut Vec<(Rect, KeyTarget)>,
) -> Vec<Span<'static>> {
    let mut cx = x;
    let mut spans = Vec::new();
    for (i, k) in query::key_seqs(app, pane, action).into_iter().enumerate() {
        if i > 0 {
            spans.push(Span::styled(KEYS_APART, Style::new().fg(t.dim)));
            cx += KEYS_APART.width() as u16;
        }
        let label = k.label();
        let rect = Rect {
            x: cx,
            y,
            width: label.width() as u16,
            height: 1,
        };
        targets.extend(target(pane, action, Some(k), rect));
        let on = query::rekey(app).view().button
            == Some(KeyTarget {
                pane,
                action,
                key: k,
            });
        spans.push(Span::styled(
            label.clone(),
            if on {
                Style::new().fg(t.bg).bg(t.acc2)
            } else {
                Style::new().fg(t.fg)
            },
        ));
        cx += label.width() as u16;
    }
    spans.push(Span::raw(" "));
    spans
}

/// The area of the key float in the middle of `area`: 70 chars wide, as high as its lines.
pub(super) fn key_float_rect(app: &App, area: Rect) -> Rect {
    super::layers::centered(area, 70, query::rekey(app).view().rows + 2)
}

/// The key float in the area `r` of its layer, over everything (REKEY-2, REKEY-3, REKEY-11,
/// REKEY-15, REKEY-25, REKEY-26, REKEY-29): the float draws itself, and the root keeps the places
/// of its buttons.
pub(in crate::core) fn draw_key_float(
    f: &mut Frame,
    app: &App,
    fr: &mut Cache,
    t: &Theme,
    r: Rect,
) {
    let look = Look {
        fg: t.fg,
        bg: t.bg,
        dim: t.dim,
        acc: t.acc,
        acc2: t.acc2,
        del: t.del,
        panel: t.panel,
    };
    let names = info::names(app);
    // The keys of the action of the open float, which it draws (REKEY-1).
    let target = query::rekey(app).view().float;
    let keys = target.map_or_else(Vec::new, |t| query::key_seqs(app, t.pane, t.action));
    let buttons = query::rekey(app).draw(f, r, &look, &keys, &names, fr.now().instant);
    fr.float_buttons.extend(buttons);
}
