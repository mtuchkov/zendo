use ratatui::layout::{Position, Rect};
use ratatui::text::Line;
use ratatui::widgets::Widget;

use super::Ui;

#[derive(Debug, PartialEq, Eq)]
enum Parent {
    Own,
    Child(u8, Position),
}

#[test]
fn a_child_draws_with_its_own_messages() {
    // COMP-5, MOUSE-3, MOUSE-6: the child names no parent; the parent adds the address, and the
    // hits keep the order of drawing.
    let mut ui = Ui::new(Rect::new(0, 0, 10, 2));
    ui.on_click(Rect::new(0, 0, 10, 2), |_| Parent::Own);
    ui.child(
        |(id, at)| Parent::Child(id, at),
        |child: &mut Ui<(u8, Position)>| {
            Line::from("tile").render(Rect::new(2, 1, 4, 1), &mut child.buffer);
            child.on_click(Rect::new(2, 1, 4, 1), |at| (7, at));
        },
    );
    assert_eq!(
        ui.buffer[(2, 1)].symbol(),
        "t",
        "the child drew into the frame of its parent"
    );
    let [below, top] = &ui.hits[..] else {
        panic!("two hits")
    };
    assert_eq!((below.click)(Position::ORIGIN), Parent::Own);
    assert_eq!(
        (top.area, (top.click)(Position::new(1, 0))),
        (Rect::new(2, 1, 4, 1), Parent::Child(7, Position::new(1, 0)))
    );
}
