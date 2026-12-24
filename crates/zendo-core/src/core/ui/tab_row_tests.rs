use super::{Modifier, cut, server_text, tab_style, window};
use crate::core::shared::theme;
use crate::core::times;
use std::time::Duration;

#[test]
fn all_tabs_show_while_they_fit() {
    // TABS-5
    assert_eq!(window(&[5, 5, 5], 1, 20), (0, 3));
}

#[test]
fn the_tabs_around_the_active_one_show_when_they_do_not_fit() {
    // TABS-12: each end with more tabs takes a mark of 2 columns.
    assert_eq!(window(&[5, 5, 5, 5, 5], 2, 14), (2, 4));
    assert_eq!(window(&[5, 5, 5, 5, 5], 0, 14), (0, 2));
    assert_eq!(window(&[5, 5, 5, 5, 5], 4, 14), (3, 5));
}

#[test]
fn the_active_tab_shows_also_when_it_is_too_wide() {
    assert_eq!(window(&[5, 40, 5], 1, 10), (1, 2));
}

#[test]
fn a_name_is_cut_by_its_width_on_the_screen() {
    // TABS-12: wide chars take two columns.
    let c = cut("日本語日本語", 5);
    assert!(
        unicode_width::UnicodeWidthStr::width(c.as_str()) <= 5,
        "{c}"
    );
    assert!(c.ends_with('…'));
    assert_eq!(cut("abc", 5), "abc");
}

// NAV-4, LSP-16, TABS-12: the server takes at most half of the tab row: its whole text while it
// fits there, else a short form, else nothing, so that the active tab keeps its room.
#[test]
fn the_server_takes_at_most_half_of_the_tab_row() {
    use crate::core::shared::lsp::shows::Shows;
    let now = times::now().instant;
    let reading = Shows::Reading {
        name: "rust-analyzer".into(),
        percent: Some(42),
        since: now,
    };
    assert_eq!(
        server_text(&reading, now, 120).as_deref(),
        Some("·   rust-analyzer 42%")
    );
    assert_eq!(server_text(&reading, now, 40).as_deref(), Some("·   42%"));
    let waits = Shows::Waits {
        name: "rust-analyzer".into(),
        next: now + Duration::from_secs(42),
    };
    assert_eq!(
        server_text(&waits, now, 80).as_deref(),
        Some("rust-analyzer: starts again in 42 s")
    );
    assert_eq!(server_text(&waits, now, 40).as_deref(), Some("↻ 42 s"));
    assert_eq!(server_text(&waits, now, 10), None, "no room");
}

// TABS-5, TABS-6, TABS-21, TABS-22: the color of a tab tells whose file it holds: the background
// while the tab is active, the ink on the page while it is not.
#[test]
fn the_color_of_a_tab_tells_whose_file_it_holds() {
    use crate::core::docs::tabs::whose::Whose;
    let t = theme::THEMES[0];
    let colors = |active, whose| {
        let s = tab_style(&t, active, whose);
        (s.fg, s.bg)
    };
    assert_eq!(colors(true, Whose::Ours), (Some(t.bg), Some(t.acc)));
    assert_eq!(colors(false, Whose::Ours), (Some(t.bg), Some(t.acc2)));
    assert_eq!(colors(true, Whose::Foreign), (Some(t.bg), Some(t.foreign)));
    assert_eq!(colors(false, Whose::Foreign), (Some(t.foreign), Some(t.bg)));
    assert_eq!(colors(true, Whose::Outside), (Some(t.bg), Some(t.danger)));
    assert_eq!(colors(false, Whose::Outside), (Some(t.danger), Some(t.bg)));
    for whose in [Whose::Ours, Whose::Foreign, Whose::Outside] {
        assert!(
            tab_style(&t, true, whose)
                .add_modifier
                .contains(Modifier::BOLD),
            "the active tab is bold"
        );
    }
}
