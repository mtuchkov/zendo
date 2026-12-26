//! The frame without an app (ADR 0008): what the view drew, as elements for the mouse.
use super::{Focus, Frame, Rect};
use crate::core::app::Target;
use crate::core::screen::rekey::KeyTarget;
use crate::keys;
use crate::keys::Pane;
use crate::text::select::Region;

// MOUSE-3, MOUSE-4: the frame names each element that the view drew, with its place, the lower
// ones first: a pane, the text in it, a button, and the edge between two panes.
#[test]
fn a_frame_names_its_elements_for_the_mouse() {
    let mut fr = Frame::default();
    assert!(
        fr.hits().is_empty(),
        "a frame that drew nothing has no element"
    );
    let (tree, note) = (Rect::new(0, 2, 30, 20), Rect::new(30, 2, 50, 20));
    fr.pane_rects = vec![(Focus::Tree, tree), (Focus::Note, note)];
    fr.regions.push((Region::Note, Rect::new(32, 2, 46, 20)));
    fr.music_button = Some(Rect::new(60, 0, 9, 1));
    let hits = fr.hits();
    let at = |target: Target| {
        hits.iter()
            .position(|(_, shown)| *shown == target)
            .unwrap_or_else(|| panic!("{target:?} is not in {hits:?}"))
    };
    assert_eq!(hits[at(Target::Pane(Focus::Tree))].0, tree);
    assert!(
        at(Target::Pane(Focus::Note)) < at(Target::Region(Region::Note)),
        "the text is over its pane"
    );
    assert_eq!(hits[at(Target::Music)].0, Rect::new(60, 0, 9, 1));
    // PANES-10: the edge of the note pane, and the column on each side of it.
    assert_eq!(
        hits[at(Target::Edge(Focus::Note))].0,
        Rect::new(29, 2, 3, 20)
    );
    assert!(
        !hits
            .iter()
            .any(|(_, shown)| *shown == Target::Edge(Focus::Tree)),
        "the first pane has no edge at its left side"
    );
}

// MOUSE-4, MOUSE-5: a modal layer covers what the frame drew before it: only its background on
// the whole screen, the layer and what it draws after it are elements for the mouse.
#[test]
fn a_modal_layer_covers_the_elements_under_it() {
    use crate::core::app::overlays::Overlay;
    let mut fr = Frame {
        pane_rects: vec![(Focus::Tree, Rect::new(0, 2, 30, 20))],
        screen: Rect::new(0, 0, 80, 24),
        ..Frame::default()
    };
    fr.tree_rows.push((Rect::new(0, 3, 30, 1), 1));
    fr.session_buttons.push((Rect::new(78, 2, 2, 1), 0));
    fr.cover();
    fr.layers.push((Overlay::Help, Rect::new(10, 2, 60, 20)));
    let key = KeyTarget {
        pane: Pane::Read,
        action: "help",
        key: keys::KeySeq::parse("f1").unwrap(),
    };
    fr.key_targets.push((Rect::new(14, 5, 6, 1), key));
    let hits = fr.hits();
    let targets: Vec<&Target> = hits.iter().map(|(_, target)| target).collect();
    assert!(
        matches!(
            &targets[..],
            [
                Target::Backdrop(Overlay::Help),
                Target::Layer(Overlay::Help),
                Target::Key(_)
            ]
        ),
        "{targets:?}"
    );
    assert_eq!(
        hits[0].0, fr.screen,
        "the background of the layer is the whole screen"
    );
}
