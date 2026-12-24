//! The styles of the inks in each theme (MODEL-7).
use super::{Hue, Ink, Line, Modifier, Row, Span, Style, TABLE_STRIPE, mix};
use crate::core::shared::theme::THEMES;
use crate::testing::assert_cells;
use crate::text::highlight::Kind;

// MODEL-7: an ink is a style of the theme: the colors of its slots and its modifiers; no ink is
// no style, and the stripe of a table is the mix of the page and the text (NOTE-34).
#[test]
fn an_ink_is_a_style_of_each_theme() {
    for t in &THEMES {
        assert_eq!(Ink::default().style(t), Style::new());
        assert_eq!(
            Ink::of(Hue::Acc).bold().style(t),
            Style::new().fg(t.acc).add_modifier(Modifier::BOLD)
        );
        assert_eq!(
            Ink::of(Hue::Bg).bg(Hue::Acc2).style(t),
            Style::new().fg(t.bg).bg(t.acc2)
        );
        assert_eq!(
            Ink::of(Hue::Del).crossed().italic().underlined().style(t),
            Style::new()
                .fg(t.del)
                .add_modifier(Modifier::CROSSED_OUT | Modifier::ITALIC | Modifier::UNDERLINED)
        );
        assert_eq!(
            Ink::default().bg(Hue::Stripe).style(t),
            Style::new().bg(mix(t.bg, t.fg, TABLE_STRIPE))
        );
        let slots = [
            (Hue::Fg, t.fg),
            (Hue::Dim, t.dim),
            (Hue::Line, t.line),
            (Hue::Acc, t.acc),
            (Hue::Acc2, t.acc2),
            (Hue::Add, t.add),
            (Hue::Del, t.del),
            (Hue::Bg, t.bg),
            (Hue::Panel, t.panel),
            (Hue::Sel, t.sel),
        ];
        assert!(
            slots
                .iter()
                .all(|(hue, color)| hue.color(t) == Some(*color))
        );
    }
}

// MODEL-7: a row is a line of the theme: a span for each piece, the fill as the style of the
// line, and a kind of code over the ink of its piece.
#[test]
fn a_row_is_a_line_of_the_theme() {
    use crate::text::ink::{Tone, piece};
    let t = &THEMES[1];
    let code = (
        "fn".to_string(),
        Tone {
            ink: Ink::of(Hue::Fg).bg(Hue::Panel),
            kind: Kind::Keyword,
        },
    );
    let row =
        Row::of(vec![piece("  ", Ink::default()), code]).filled(Ink::default().bg(Hue::Panel));
    let want = Line::from(vec![
        Span::raw("  "),
        Span::styled("fn", Style::new().fg(t.acc).bg(t.panel)),
    ])
    .style(Style::new().bg(t.panel));
    assert_eq!(row.line(t), want);
    assert_cells(
        &[row, Row::default()],
        &[want, Line::raw("")],
        t,
        "a row of code",
    );
}

// WORK-5: the backgrounds of the added and removed lines of the delta and of their changed words
// are the mixes of the background of each theme with its color of added and of removed text.
#[test]
fn the_hues_of_the_delta_mix_the_colors_of_the_theme() {
    use super::{ADD_BG, ADD_EM, DEL_BG, DEL_EM};
    for t in THEMES.iter() {
        let want = [
            (Hue::AddBg, mix(t.bg, t.add, ADD_BG)),
            (Hue::AddEm, mix(t.bg, t.add, ADD_EM)),
            (Hue::DelBg, mix(t.bg, t.del, DEL_BG)),
            (Hue::DelEm, mix(t.bg, t.del, DEL_EM)),
        ];
        for (hue, color) in want {
            assert_eq!(hue.color(t), Some(color), "{} {hue:?}", t.name);
        }
    }
}
