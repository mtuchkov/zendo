//! The layers of the layout: one for each overlay, in the order of the stack, over panels that do
//! not move (LAYOUT-5, LAYOUT-6).
use super::{App, ScreenLayout, layout};
use crate::core::app::new::tests;
use crate::core::app::new::tests::state_in;
use crate::core::app::overlays::Overlay;
use crate::core::app::{Commands, Msg, find, input, step};
use crate::core::screen::tips;
use crate::core::shared::read_place;
use crate::core::times;
use crate::core::ui;
use crate::keys::Pane;
use crate::text::decor::Decor;
use zendo_test_support::testing::screen::test_terminal;

/// A model of 160 × 40 with the file tree open.
fn app() -> App {
    let mut app = tests::app();
    state_in(&mut app).tree = true;
    step::update(
        &mut app,
        Msg::Resize {
            width: 160,
            height: 40,
        },
        times::now(),
    );
    app
}

fn overlays(lay: &ScreenLayout) -> Vec<Overlay> {
    lay.layers.iter().map(|layer| layer.overlay).collect()
}

// LAYOUT-5: the layout gives a layer for each open overlay, in the order of the stack, and each
// layer lies inside the screen.
#[test]
fn the_layout_gives_a_layer_for_each_overlay_in_the_order_of_the_stack() {
    let mut app = app();
    assert!(
        layout(&app, read_place::Pass::Front).layers.is_empty(),
        "no overlay, no layer"
    );
    step::update(&mut app, Msg::Tips(tips::Msg::Loaded(true)), times::now());
    step::update(
        &mut app,
        Msg::Tips(tips::Msg::MusicWaits(false)),
        times::now(),
    );
    step::update(&mut app, Msg::Tick, times::now());
    input::open_help(&mut app, Pane::Read);
    let lay = layout(&app, read_place::Pass::Front);
    assert_eq!(overlays(&lay), [Overlay::Tips, Overlay::Help]);
    for layer in &lay.layers {
        assert!(
            layer.area.width > 0 && layer.area.height > 0,
            "{layer:?} has an area"
        );
        assert_eq!(
            lay.area.union(layer.area),
            lay.area,
            "{layer:?} is inside the screen"
        );
    }
}

// LAYOUT-6: an overlay changes no geometry under it: the panes keep their areas while the find
// panel and the help are open.
#[test]
fn an_overlay_does_not_change_the_geometry_under_it() {
    let mut app = app();
    let mut cmds = Commands::default();
    let panes = layout(&app, read_place::Pass::Front).panes().to_vec();
    assert!(panes.len() >= 2, "the tree and the note: {panes:?}");
    find::open_find(&mut app, &mut cmds);
    let lay = layout(&app, read_place::Pass::Front);
    assert_eq!(overlays(&lay), [Overlay::Find]);
    assert_eq!(
        lay.panes(),
        &panes[..],
        "the find panel does not move the panes"
    );
    input::open_help(&mut app, Pane::Global);
    assert_eq!(
        layout(&app, read_place::Pass::Front).panes(),
        &panes[..],
        "nor does the help over it"
    );
}

// LAYOUT-4, MOUSE-2: a frame of another size than the model has stays empty and names no element
// for the mouse, as the message with the new size is on its way; a frame of the size of the model
// draws the screen and names its elements.
#[test]
fn a_frame_of_another_size_than_the_model_stays_empty() {
    let app = app();
    let draw = |(width, height): (u16, u16)| {
        let mut term = test_terminal(width, height);
        let mut hits = Vec::new();
        term.draw(|f| hits = ui::draw_screen(f, &app, times::now(), Decor::none()))
            .expect("a draw");
        let blank = term
            .backend()
            .buffer()
            .content
            .iter()
            .all(|c| c.symbol() == " ");
        (hits.len(), blank)
    };
    assert_eq!(draw((80, 24)), (0, true), "a frame of another size");
    let (hits, blank) = draw((160, 40));
    assert!(
        hits > 0 && !blank,
        "the frame of the model: {hits} elements"
    );
}
