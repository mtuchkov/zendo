//! The window of the list of a backup question, alone (S77-1, S77-2).
use super::{Window, last_scroll, window};

// WRITE-20 (S77-1, S77-2): each row of the list can show in each room, the rows of more count the
// rows that do not show, and the last scroll shows the last row with no row of more below.
#[test]
fn the_window_of_the_list_shows_each_row_and_counts_the_rest() {
    for (n, room, scroll) in (0..30)
        .flat_map(|n| (0..12).flat_map(move |room| (0..34).map(move |scroll| (n, room, scroll))))
    {
        let w = window(n, room, scroll);
        let case = format!("{n} rows, room {room}, scroll {scroll}: {w:?}");
        assert!(
            w.len + usize::from(w.above) + usize::from(w.below) <= room,
            "{case}"
        );
        assert_eq!(
            w.above,
            w.start > 0 && room >= 2,
            "a row of more above when rows are above: {case}"
        );
        assert!(!w.below || w.start + w.len < n, "{case}");
        assert!(
            w.below || w.start + w.len == n || room < 3,
            "a row of more below when rows are below: {case}"
        );
        assert!(
            w.start <= last_scroll(n, room) && w.start + w.len <= n,
            "{case}"
        );
        assert!(
            room == 0 || n == 0 || w.len >= 1,
            "a row of the list shows: {case}"
        );
        let last = window(n, room, last_scroll(n, room));
        assert!(
            room == 0 || last.start + last.len == n,
            "the last scroll shows the last row: {case}"
        );
    }
    assert_eq!(
        window(36, 10, 0),
        Window {
            start: 0,
            len: 9,
            above: false,
            below: true
        }
    );
    assert_eq!(
        window(36, 10, 100),
        Window {
            start: 27,
            len: 9,
            above: true,
            below: false
        }
    );
    assert_eq!(
        window(36, 10, 5),
        Window {
            start: 5,
            len: 8,
            above: true,
            below: true
        }
    );
}
