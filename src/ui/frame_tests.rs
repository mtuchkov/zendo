//! The frame without an app (ADR 0008): what the view drew, as elements for the mouse.
use super::*;
use crate::app::Target;
use crate::text::select::Region;

// MOUSE-3, MOUSE-4: the frame names each element that the view drew, with its place, the lower
// ones first: a pane, the text in it, a button, and the edge between two panes.
#[test]
fn a_frame_names_its_elements_for_the_mouse() {
    let mut fr = Frame::default();
    assert!(fr.hits().is_empty(), "a frame that drew nothing has no element");
    let (tree, note) = (Rect::new(0, 2, 30, 20), Rect::new(30, 2, 50, 20));
    fr.pane_rects = vec![(Focus::Tree, tree), (Focus::Note, note)];
    fr.regions.push((Region::Note, Rect::new(32, 2, 46, 20)));
    fr.music_button = Some(Rect::new(60, 0, 9, 1));
    let hits = fr.hits();
    let at = |target: Target| hits.iter().position(|(_, shown)| *shown == target).unwrap_or_else(|| panic!("{target:?} is not in {hits:?}"));
    assert_eq!(hits[at(Target::Pane(Focus::Tree))].0, tree);
    assert!(at(Target::Pane(Focus::Note)) < at(Target::Region(Region::Note)), "the text is over its pane");
    assert_eq!(hits[at(Target::Music)].0, Rect::new(60, 0, 9, 1));
    // PANES-10: the edge of the note pane, and the column on each side of it.
    assert_eq!(hits[at(Target::Edge(Focus::Note))].0, Rect::new(29, 2, 3, 20));
    assert!(!hits.iter().any(|(_, shown)| *shown == Target::Edge(Focus::Tree)), "the first pane has no edge at its left side");
}
