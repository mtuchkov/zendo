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
