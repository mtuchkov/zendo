use super::{Move, View};

fn view(height: usize) -> View {
    View::new(1, "/docs/big.log".into(), height)
}

// A6b stage 3a: End shows the last lines of the document, with the cursor on the last
// one; Home the first lines.
#[test]
fn end_and_home_show_the_ends_of_the_document() {
    let mut v = view(30);
    v.moved(Some(Move::End), 30, 1_000_000);
    assert_eq!((v.lines(), v.row()), (999_970..1_000_000, 999_999));
    v.moved(Some(Move::Home), 30, 1_000_000);
    assert_eq!((v.lines(), v.row()), (0..30, 0));
}

// A6b stage 3a: the cursor moves by lines and the view follows it with a margin, as in the
// read view of a note; a move past the ends stops at them.
#[test]
fn the_view_follows_the_cursor() {
    let mut v = view(30);
    v.moved(Some(Move::Lines(27)), 30, 1000);
    assert_eq!((v.top(), v.row()), (1, 27));
    v.moved(Some(Move::Lines(27)), 30, 1000);
    assert_eq!((v.top(), v.row()), (28, 54));
    v.moved(Some(Move::Lines(-1000)), 30, 1000);
    assert_eq!((v.top(), v.row()), (0, 0));
    v.moved(Some(Move::Lines(isize::MAX)), 30, 1000);
    assert_eq!((v.top(), v.row()), (970, 999));
}

// A6b stage 3a: the wheel moves the view and the cursor; a shorter document or a lower
// screen keeps the view in the document.
#[test]
fn the_wheel_and_a_new_size_keep_the_view_in_the_document() {
    let mut v = view(30);
    v.moved(Some(Move::Wheel { up: false, n: 5 }), 30, 1000);
    assert_eq!(
        (v.top(), v.row()),
        (5, 8),
        "the cursor stays on the screen, with its margin"
    );
    v.moved(Some(Move::Wheel { up: false, n: 5000 }), 30, 1000);
    assert_eq!((v.top(), v.row()), (970, 973));
    v.moved(Some(Move::Wheel { up: true, n: 9 }), 30, 1000);
    assert_eq!((v.top(), v.row()), (961, 973));
    v.moved(Some(Move::End), 30, 1000);
    v.moved(None, 30, 500);
    assert_eq!((v.lines(), v.row()), (470..500, 499));
    v.moved(None, 10, 500);
    assert_eq!(v.lines(), 490..500, "the cursor stays on the screen");
    let mut short = view(30);
    short.moved(Some(Move::End), 30, 10);
    assert_eq!((short.lines(), short.row()), (0..30, 9));
}

// DOC-28 (A6b), A6W-120: a move to a line past the end waits for that line: a later count that
// reaches it takes the view there, a count that does not leaves the view, and a move of the user
// or a new open ends the wait.
#[test]
fn a_line_past_the_end_waits_until_a_move() {
    let mut v = view(30);
    v.moved(
        Some(Move::To {
            top: None,
            row: 2_500,
        }),
        30,
        2_000,
    );
    assert_eq!((v.row(), v.missed()), (1_999, Some(2_500)));
    v.moved(None, 30, 2_400);
    assert_eq!(
        (v.row(), v.missed()),
        (1_999, Some(2_500)),
        "the count does not reach it yet"
    );
    v.moved(None, 30, 3_000);
    assert_eq!((v.top(), v.row(), v.missed()), (2_497, 2_500, None));
    for drop in [
        |v: &mut View| v.moved(Some(Move::Lines(1)), 30, 2_000),
        View::forget,
    ] {
        let mut v = view(30);
        v.moved(
            Some(Move::To {
                top: None,
                row: 2_500,
            }),
            30,
            2_000,
        );
        drop(&mut v);
        v.moved(None, 30, 3_000);
        assert_eq!(v.missed(), None);
        assert!(v.row() < 2_000, "{}", v.row());
    }
}
