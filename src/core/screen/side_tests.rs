//! The side panels alone (COMP-4).
use super::{Msg, Side, SidePanels};

const ALL: [Side; 4] = [Side::Tree, Side::Chat, Side::Delta, Side::Theme];

fn open(side: &[Side]) -> [(Side, bool); 4] {
    ALL.map(|s| (s, side.contains(&s)))
}

/// No width of the user for the file tree and the chat.
const NONE: (Option<u16>, Option<u16>) = (None, None);

/// The view of `p` on a screen `width` wide (`None` before its first size) with the side panels
/// `shows` open, a note of at least 50 columns, side panels of at least 30, and the widths that
/// the user gave the file tree and the chat.
fn view(
    p: &SidePanels,
    width: Option<u16>,
    shows: &[Side],
    (tree, chat): (Option<u16>, Option<u16>),
) -> Vec<Side> {
    let given = ALL.map(|s| match s {
        Side::Tree => (s, tree),
        Side::Chat => (s, chat),
        _ => (s, None),
    });
    p.view(width, 50, open(shows), ALL.map(|s| (s, 30)), given)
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
    let three = [Side::Chat, Side::Tree, Side::Delta];
    assert_eq!(view(&p, Some(119), &three, NONE), [Side::Delta]);
    assert_eq!(view(&p, Some(120), &three, NONE), [Side::Tree, Side::Delta]);
    assert_eq!(view(&p, Some(179), &three, NONE), [Side::Tree, Side::Delta]);
    assert_eq!(
        view(&p, Some(180), &three, NONE),
        [Side::Tree, Side::Chat, Side::Delta]
    );
    p.update(Msg::Follow(open(&[Side::Chat, Side::Tree])));
    let two = [Side::Chat, Side::Tree];
    assert_eq!(
        view(&p, Some(150), &two, NONE),
        [Side::Tree, Side::Chat],
        "the chat shows again"
    );
}

// SIDE-1, SIDE-4: the view gives the side panels that show from left to right: the file
// tree and the chat next to the note, the delta and the theme picker beyond the chat in the order
// of their opening. Before the first size of the screen, all the open side panels show; a panel
// that opened since the last `Follow` comes last.
#[test]
fn the_view_gives_the_side_panels_from_left_to_right() {
    let mut p = SidePanels::default();
    p.update(Msg::Follow(open(&[Side::Theme])));
    p.update(Msg::Follow(open(&[Side::Theme, Side::Chat, Side::Delta])));
    let all = [Side::Theme, Side::Chat, Side::Delta, Side::Tree];
    let shown = [Side::Tree, Side::Chat, Side::Theme, Side::Delta];
    assert_eq!(view(&p, Some(400), &all, NONE), shown);
    assert_eq!(view(&p, None, &all, NONE), shown, "before the first size");
    assert_eq!(
        view(&p, Some(119), &all, NONE),
        [Side::Tree],
        "the tree is new: it opened last"
    );
}

// SIDE-10, SIDE-11, PANES-11: with the widths that the user gave them, the side panels that the
// class shows lose the one opened first while the note has less than its least width; the one
// opened last always shows. With no width of the user, all of them show.
#[test]
fn the_widths_of_the_user_hide_the_side_panel_opened_first() {
    let mut p = SidePanels::default();
    p.update(Msg::Follow(open(&[Side::Tree])));
    p.update(Msg::Follow(open(&[Side::Tree, Side::Chat])));
    let two = [Side::Tree, Side::Chat];
    assert_eq!(
        view(&p, Some(150), &two, (Some(40), Some(55))),
        [Side::Tree, Side::Chat],
        "40 + 55 + 50 fit"
    );
    assert_eq!(
        view(&p, Some(150), &two, (Some(40), Some(80))),
        [Side::Chat],
        "the tree, opened first, hides"
    );
    assert_eq!(
        view(&p, Some(150), &two, (Some(140), Some(140))),
        [Side::Chat],
        "the one opened last shows"
    );
    assert_eq!(
        view(&p, Some(150), &two, (Some(80), None)),
        [Side::Chat],
        "80 + the least 30 + 50: the tree hides"
    );
    assert_eq!(
        view(&p, Some(150), &two, (None, None)),
        [Side::Tree, Side::Chat],
        "no width of the user"
    );
    assert_eq!(
        view(&p, None, &two, (Some(140), Some(140))),
        [Side::Tree, Side::Chat],
        "before the first size, all show"
    );
}
