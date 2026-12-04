use super::*;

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
    assert!(unicode_width::UnicodeWidthStr::width(c.as_str()) <= 5, "{c}");
    assert!(c.ends_with('…'));
    assert_eq!(cut("abc", 5), "abc");
}
