use ratatui::layout::{Position, Rect, Size};

use super::HitMap;
use crate::tea_demo::core::{Hit, Msg};

#[test]
fn the_top_element_gets_the_click() {
    // MOUSE-1, MOUSE-4, MOUSE-6: the later element covers the earlier one, and gets local
    // coordinates.
    let hits = vec![
        Hit {
            area: Rect::new(0, 0, 10, 10),
            click: Box::new(|_| Msg::Quit),
        },
        Hit {
            area: Rect::new(5, 5, 10, 5),
            click: Box::new(|at| Msg::Resize(Size::new(at.x, at.y))),
        },
    ];
    let map = HitMap::new(Rect::new(0, 0, 20, 10), hits);
    assert_eq!(map.click(Position::new(1, 1)), Some(Msg::Quit));
    assert_eq!(
        map.click(Position::new(7, 6)),
        Some(Msg::Resize(Size::new(2, 1)))
    );
    assert_eq!(map.click(Position::new(16, 1)), None, "nothing there");
    assert_eq!(map.click(Position::new(50, 50)), None, "outside the frame");
}

#[test]
fn a_frame_away_from_the_origin_maps_its_cells() {
    // MOUSE-4
    let hits = vec![Hit {
        area: Rect::new(12, 7, 2, 2),
        click: Box::new(|_| Msg::Quit),
    }];
    let map = HitMap::new(Rect::new(10, 5, 5, 5), hits);
    assert_eq!(map.click(Position::new(13, 8)), Some(Msg::Quit));
    assert_eq!(map.click(Position::new(11, 6)), None);
}
