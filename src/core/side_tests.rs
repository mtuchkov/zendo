//! The side panels alone (COMP-4).
use super::*;

fn open(side: &[Side]) -> [(Side, bool); 4] {
    [Side::Tree, Side::Chat, Side::Delta, Side::Theme].map(|s| (s, side.contains(&s)))
}

// COMP-4, SIDE-2, SIDE-3, SIDE-4, SIDE-5, SIDE-6: the order of opening decides which side panels
// show in each class of the screen; a panel that closes gives its place back.
#[test]
fn the_side_panels_run_alone() {
    let mut p = SidePanels::default();
    p.update(Msg::Follow(open(&[Side::Chat])));
    p.update(Msg::Follow(open(&[Side::Chat, Side::Tree])));
    p.update(Msg::Follow(open(&[Side::Chat, Side::Tree, Side::Delta])));
    assert_eq!(p.order(), [Side::Chat, Side::Tree, Side::Delta]);
    let three = |side| side != Side::Theme;
    assert_eq!(p.shown(Class::Narrow, three), [Side::Delta]);
    assert_eq!(p.shown(Class::Standard, three), [Side::Tree, Side::Delta]);
    assert_eq!(p.shown(Class::Ultrawide, three), [Side::Chat, Side::Tree, Side::Delta]);
    p.update(Msg::Follow(open(&[Side::Chat, Side::Tree])));
    let two = |side| matches!(side, Side::Chat | Side::Tree);
    assert_eq!(p.shown(Class::Standard, two), [Side::Chat, Side::Tree], "the chat shows again");
    assert_eq!((class(119), class(120), class(179), class(180)), (Class::Narrow, Class::Standard, Class::Standard, Class::Ultrawide));
}
