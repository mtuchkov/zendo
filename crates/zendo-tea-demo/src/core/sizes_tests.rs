use ratatui::layout::Rect;

use super::{Sides, sides};

#[test]
fn sides_follow_the_smallest_side() {
    // TEA-5, TEA-6: a row counts as two columns, because a cell is twice as high as wide. A side
    // is at most 1/8 of the smaller side of the field, and at least 10 columns or 5 rows.
    let sides_of = |w, h| sides(Rect::new(0, 0, w, h));
    assert_eq!(
        sides_of(211, 51),
        Some(Sides {
            width: 10..=12,
            height: 5..=6
        })
    );
    assert_eq!(
        sides_of(80, 40),
        Some(Sides {
            width: 10..=10,
            height: 5..=5
        })
    );
    assert_eq!(
        sides_of(160, 100),
        Some(Sides {
            width: 10..=20,
            height: 5..=10
        })
    );
    assert_eq!(sides_of(79, 200), None);
    assert_eq!(sides_of(200, 39), None);
}
