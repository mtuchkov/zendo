use crate::core::app::{App, At, Target};
use crate::core::ui;
use crate::core::ui::status_keys::group_label;
use crate::core::ui::{Cache, Pass};
use crate::text::decor::Decor;
use ratatui::Frame;
use ratatui::layout::Rect;

// The status bar names a group of keys at once: `h/j/k/l cursor`, `^⇧h/j/k/l select`.
#[test]
fn a_group_of_keys_has_one_label() {
    assert_eq!(group_label(&["h", "j", "k", "l"]), "h/j/k/l");
    assert_eq!(group_label(&["^⇧h", "^⇧j", "^⇧k", "^⇧l"]), "^⇧h/j/k/l");
    assert_eq!(group_label(&["a", "^b"]), "a/^b");
}

// VIEW-1 (ADR 0050): the view only reads the model. Each entry of the view takes the model as
// `&App`, and the compiler holds it with the type of the entry: a `&mut App` in an entry does not
// coerce to its pin (E0308).
#[test]
fn the_view_draws_from_a_shared_model() {
    let _: for<'a, 'f, 'b, 'd> fn(&'a mut Frame<'f>, &'b App, At, Pass, &'d Decor) -> Cache<'d> =
        ui::draw;
}

// VIEW-1 (ADR 0050): the float over the screen behind it reads the model too.
#[test]
fn the_view_draws_the_float_from_a_shared_model() {
    let _: for<'a, 'f, 'b, 'd> fn(&'a mut Frame<'f>, &'b App, Cache<'d>) -> Cache<'d> =
        ui::draw_over;
}

/// The places of a frame that the wrapper of the view gives the runtime for the mouse.
type Places = Vec<(Rect, Target)>;

// VIEW-1 (ADR 0050): the wrapper that the runtime calls for each frame reads the model too.
#[test]
fn the_view_draws_the_screen_from_a_shared_model() {
    let _: for<'a, 'f, 'b, 'd> fn(&'a mut Frame<'f>, &'b App, At, &'d Decor) -> Places =
        ui::draw_screen;
}
